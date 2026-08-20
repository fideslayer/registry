use std::sync::Arc;

use axum::{extract::State, http::HeaderMap, Json};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;

use super::flows_create_service::create_flow as create_flow_service;
use super::mcp_context::verify_gateway_context;
use super::{
    load_flows, mcp_error, normalized_system_id, visible_flows, ApiError, AppState,
    CreateFlowRequest, Flow, GatewayPrincipal, McpError,
};

const TOKEN_VERSION: &str = "mcp-precondition-v1";
const TOKEN_TTL_SECONDS: i64 = 60;
type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowSelection {
    pub(crate) id: String,
    pub(crate) name: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowDiscoveryRequest {
    pub(crate) system_id: String,
    #[serde(default = "default_catalog")]
    pub(crate) catalog: String,
    #[serde(default)]
    pub(crate) operation: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct McpFlowDiscoveryResponse {
    pub(crate) catalog: String,
    pub(crate) system_id: String,
    pub(crate) flows: Vec<Flow>,
    pub(crate) capability_token: String,
    pub(crate) expires_at: i64,
    pub(crate) source_operation: String,
    pub(crate) target_operation: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowCreateRequest {
    pub(crate) capability_token: String,
    pub(crate) system_id: String,
    #[serde(default = "default_catalog")]
    pub(crate) catalog: String,
    pub(crate) selected_flows: Vec<McpFlowSelection>,
    pub(crate) name: Option<String>,
    pub(crate) skill: String,
    pub(crate) mermaid_flowchart: Option<String>,
    #[serde(default)]
    pub(crate) report_ids: Vec<String>,
    #[serde(flatten)]
    pub(crate) _future: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    v: String,
    iat: i64,
    exp: i64,
    principal: String,
    workspace: String,
    system: String,
    catalog: String,
    source: String,
    target: String,
    flows: Vec<McpFlowSelection>,
}

fn default_catalog() -> String {
    "flows".to_string()
}

#[utoipa::path(
    post,
    path = "/api/v1/mcp/flows/discover",
    operation_id = "list_flows_for_precondition",
    extensions(("x-mcp-expose" = json!(true))),
    request_body = McpFlowDiscoveryRequest,
    responses((status = 200, description = "Authorized flow catalog and short-lived creation capability", body = McpFlowDiscoveryResponse))
)]
pub(crate) async fn discover_mcp_flows(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<McpFlowDiscoveryRequest>,
) -> Result<Json<McpFlowDiscoveryResponse>, ApiError> {
    let principal = gateway_principal(&state, &headers)?;
    let system_id = normalized_system_id(&request.system_id)?;
    if request.catalog != "flows"
        || request
            .operation
            .as_deref()
            .is_some_and(|op| op != "create")
    {
        return Err(ApiError::BadRequest(
            "unsupported MCP flow catalog or operation".to_string(),
        ));
    }
    let flows = state.with_db(|db| {
        let flows = load_flows(db)?;
        Ok(visible_flows(db, flows, &principal)
            .into_iter()
            .filter(|flow| flow.system_id.as_deref() == Some(system_id.as_str()))
            .collect::<Vec<_>>())
    })?;
    let now = chrono::Utc::now().timestamp();
    let expires_at = now + TOKEN_TTL_SECONDS;
    let selected = flows
        .iter()
        .map(|flow| McpFlowSelection {
            id: flow.id.clone(),
            name: flow.name.clone(),
        })
        .collect();
    let capability_token = mint_token(
        &state,
        Claims {
            v: TOKEN_VERSION.to_string(),
            iat: now,
            exp: expires_at,
            principal: principal.user_id.clone(),
            workspace: principal.workspace_id.clone(),
            system: system_id.clone(),
            catalog: "flows".to_string(),
            source: "mcp.discover_flows".to_string(),
            target: "mcp.create_flow".to_string(),
            flows: selected,
        },
    )?;
    Ok(Json(McpFlowDiscoveryResponse {
        catalog: "flows".to_string(),
        system_id,
        flows,
        capability_token,
        expires_at,
        source_operation: "mcp.discover_flows".to_string(),
        target_operation: "mcp.create_flow".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/mcp/flows/create",
    operation_id = "create_flow_after_discovery",
    extensions(("x-mcp-expose" = json!(true))),
    request_body = McpFlowCreateRequest,
    responses((status = 200, description = "Created flow after MCP read-before-mutation validation", body = Flow))
)]
pub(crate) async fn create_mcp_flow(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<McpFlowCreateRequest>,
) -> Result<Json<Flow>, ApiError> {
    let principal = gateway_principal(&state, &headers)?;
    let claims = verify_token(
        &state,
        &request.capability_token,
        chrono::Utc::now().timestamp(),
    )
    .map_err(|_| ApiError::Forbidden)?;
    if claims.principal != principal.user_id
        || claims.workspace != principal.workspace_id
        || claims.system != normalized_system_id(&request.system_id)?
        || claims.catalog != request.catalog.trim().to_ascii_lowercase()
        || claims.source != "mcp.discover_flows"
        || claims.target != "mcp.create_flow"
    {
        return Err(ApiError::Forbidden);
    }
    if !selected_flows_are_in_catalog(&request.selected_flows, &claims.flows) {
        return Err(ApiError::BadRequest(
            "selected_flows must come from the discovered catalog".to_string(),
        ));
    }
    let current_flows = state.with_db(|db| {
        let flows = load_flows(db)?;
        Ok(visible_flows(db, flows, &principal)
            .into_iter()
            .filter(|flow| flow.system_id.as_deref() == Some(claims.system.as_str()))
            .collect::<Vec<_>>())
    })?;
    if request.selected_flows.iter().any(|selected| {
        !current_flows
            .iter()
            .any(|current| current.id == selected.id && current.name == selected.name)
    }) {
        return Err(ApiError::BadRequest(
            "selected_flows no longer match the authorized flow catalog".to_string(),
        ));
    }
    validate_slash_references(&request.skill, &request.selected_flows)?;
    let flow = create_flow_service(
        &state,
        &headers,
        CreateFlowRequest {
            system_id: Some(claims.system),
            name: request.name,
            skill: request.skill,
            mermaid_flowchart: request.mermaid_flowchart,
            report_ids: request.report_ids,
        },
    )
    .await?;
    Ok(Json(flow))
}

fn gateway_principal(state: &AppState, headers: &HeaderMap) -> Result<GatewayPrincipal, ApiError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| {
            ApiError::Configuration(
                "MCP_GATEWAY_CONTEXT_SECRET is required for MCP flow authoring".to_string(),
            )
        })?;
    verify_gateway_context(headers, secret, chrono::Utc::now().timestamp())
        .map_err(|_| ApiError::Forbidden)
}

fn mint_token(state: &AppState, claims: Claims) -> Result<String, ApiError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| {
            ApiError::Configuration(
                "MCP_GATEWAY_CONTEXT_SECRET is required for MCP flow authoring".to_string(),
            )
        })?;
    encode_token(secret, claims)
        .map_err(|_| ApiError::Configuration("failed to encode MCP capability".to_string()))
}

fn encode_token(secret: &str, claims: Claims) -> Result<String, serde_json::Error> {
    let body = serde_json::to_vec(&claims)?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| serde_json::Error::io(std::io::Error::other("invalid secret")))?;
    mac.update(&body);
    Ok(format!(
        "{}.{}",
        hex::encode(body),
        hex::encode(mac.finalize().into_bytes())
    ))
}

fn verify_token(state: &AppState, token: &str, now: i64) -> Result<Claims, McpError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| mcp_error(-32000, "MCP authorization failed"))?;
    verify_encoded_token(secret, token, now)
}

fn verify_encoded_token(secret: &str, token: &str, now: i64) -> Result<Claims, McpError> {
    let (body_hex, sig_hex) = token
        .split_once('.')
        .ok_or_else(|| mcp_error(-32000, "MCP authorization failed"))?;
    let body = hex::decode(body_hex).map_err(|_| mcp_error(-32000, "MCP authorization failed"))?;
    let signature =
        hex::decode(sig_hex).map_err(|_| mcp_error(-32000, "MCP authorization failed"))?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| mcp_error(-32000, "MCP authorization failed"))?;
    mac.update(&body);
    if mac.verify_slice(&signature).is_err() {
        return Err(mcp_error(-32000, "MCP authorization failed"));
    }
    let claims: Claims =
        serde_json::from_slice(&body).map_err(|_| mcp_error(-32000, "MCP authorization failed"))?;
    if claims.v != TOKEN_VERSION || now < claims.iat || now >= claims.exp {
        return Err(mcp_error(-32000, "MCP authorization failed"));
    }
    Ok(claims)
}

fn selected_flows_are_in_catalog(
    selected: &[McpFlowSelection],
    catalog: &[McpFlowSelection],
) -> bool {
    !selected.is_empty()
        && selected.iter().all(|flow| {
            catalog
                .iter()
                .any(|allowed| allowed.id == flow.id && allowed.name == flow.name)
        })
}

fn validate_slash_references(skill: &str, selected: &[McpFlowSelection]) -> Result<(), ApiError> {
    let names: std::collections::HashSet<&str> =
        selected.iter().map(|flow| flow.name.as_str()).collect();
    for word in skill
        .split_whitespace()
        .filter(|word| word.starts_with('/'))
    {
        let reference = word.trim_matches(|c: char| {
            !c.is_ascii_alphanumeric() && !matches!(c, '/' | '-' | '_' | '.')
        });
        if reference.len() < 2
            || !reference[1..]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            || !names.contains(&reference[1..])
        {
            return Err(ApiError::BadRequest(
                "slash references must name selected catalog flows".to_string(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slash_references_must_match_selected_names() {
        let selected = vec![McpFlowSelection {
            id: "1".into(),
            name: "login".into(),
        }];
        assert!(validate_slash_references("run /login now", &selected).is_ok());
        assert!(validate_slash_references("run /missing now", &selected).is_err());
    }
}
