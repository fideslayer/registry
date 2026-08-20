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

/// Version marker for stateless MCP capability tokens.
const TOKEN_VERSION: &str = "mcp-precondition-v1";
/// Lifetime of a stateless MCP capability token.
const TOKEN_TTL_SECONDS: i64 = 60;
/// HMAC implementation used to sign capability tokens.
type HmacSha256 = Hmac<Sha256>;

/// A Flow ID/name pair selected from discovery.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowSelection {
    /// Stable Flow identifier returned by discovery.
    pub(crate) id: String,
    /// Exact Flow name used by slash composition references.
    pub(crate) name: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Requests a scoped catalog discovery for a dependent operation.
pub(crate) struct McpFlowDiscoveryRequest {
    /// System whose visible Flows should be discovered.
    pub(crate) system_id: String,
    #[serde(default = "default_catalog")]
    /// Catalog kind being discovered.
    pub(crate) catalog: String,
    #[serde(default)]
    /// Dependent operation that will consume the capability.
    pub(crate) operation: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
/// Returns a visible Flow catalog and its stateless capability.
pub(crate) struct McpFlowDiscoveryResponse {
    /// Catalog kind included in the capability.
    pub(crate) catalog: String,
    /// System scope of the catalog.
    pub(crate) system_id: String,
    /// Flows visible to the authenticated principal.
    pub(crate) flows: Vec<Flow>,
    /// Signed short-lived capability consumed by the dependent operation.
    pub(crate) capability_token: String,
    /// Unix timestamp at which the capability expires.
    pub(crate) expires_at: i64,
    /// Operation that produced the capability.
    pub(crate) source_operation: String,
    /// Operation authorized to consume the capability.
    pub(crate) target_operation: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Creates a Flow after validating a prior discovery capability.
pub(crate) struct McpFlowCreateRequest {
    /// Signed capability returned by discovery.
    pub(crate) capability_token: String,
    /// System that owns the new Flow.
    pub(crate) system_id: String,
    #[serde(default = "default_catalog")]
    /// Catalog kind bound to the capability.
    pub(crate) catalog: String,
    /// Existing Flows selected by the agent for composition.
    pub(crate) selected_flows: Vec<McpFlowSelection>,
    /// Optional explicit name for the new Flow.
    pub(crate) name: Option<String>,
    /// New Flow instructions and ordered slash references.
    pub(crate) skill: String,
    /// Optional Mermaid documentation for the new Flow.
    pub(crate) mermaid_flowchart: Option<String>,
    #[serde(default)]
    /// Reports attached to the new Flow.
    pub(crate) report_ids: Vec<String>,
    #[serde(flatten)]
    /// Forward-compatible fields reserved for future precondition policies.
    pub(crate) _future: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Claims carried by a signed stateless precondition capability.
struct Claims {
    /// Capability format version.
    version: String,
    /// Unix timestamp at which the capability was issued.
    issued_at: i64,
    /// Unix timestamp at which the capability expires.
    expires_at: i64,
    /// Authenticated principal bound to the capability.
    principal: String,
    /// Workspace bound to the capability.
    workspace: String,
    /// System bound to the capability.
    system: String,
    /// Catalog kind bound to the capability.
    catalog: String,
    /// Operation that produced the capability.
    source: String,
    /// Operation authorized to consume the capability.
    target: String,
    /// Flow IDs and names returned by discovery.
    flows: Vec<McpFlowSelection>,
}

/// Supplies the default Flow catalog name.
fn default_catalog() -> String {
    "flows".to_string()
}

#[utoipa::path(
    post,
    path = "/api/v1/mcp/flows/discover",
    operation_id = "list_flows_for_precondition",
    extensions(("x-mcp-expose" = json!(true)), ("x-mcp-read-only" = json!(true))),
    request_body = McpFlowDiscoveryRequest,
    responses((status = 200, description = "Authorized flow catalog and short-lived creation capability", body = McpFlowDiscoveryResponse))
)]
/// Discovers visible Flows and mints a stateless capability for composition.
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
        &Claims {
            version: TOKEN_VERSION.to_string(),
            issued_at: now,
            expires_at,
            principal: principal.user_id,
            workspace: principal.workspace_id,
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
/// Creates a Flow after validating the discovery capability and composition.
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
    .map_err(|_error| ApiError::Forbidden)?;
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

/// Verifies the trusted gateway context and returns its principal.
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
        .map_err(|_error| ApiError::Forbidden)
}

/// Mints a signed stateless capability using the configured gateway secret.
fn mint_token(state: &AppState, claims: &Claims) -> Result<String, ApiError> {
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
        .map_err(|_error| ApiError::Configuration("failed to encode MCP capability".to_string()))
}

/// Encodes and signs capability claims without persisting them.
fn encode_token(secret: &str, claims: &Claims) -> Result<String, serde_json::Error> {
    let body = serde_json::to_vec(&claims)?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_error| serde_json::Error::io(std::io::Error::other("invalid secret")))?;
    mac.update(&body);
    Ok(format!(
        "{}.{}",
        hex::encode(body),
        hex::encode(mac.finalize().into_bytes())
    ))
}

/// Verifies a capability against the configured gateway secret.
fn verify_token(state: &AppState, token: &str, now: i64) -> Result<Claims, McpError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| mcp_error(-32000, "MCP authorization failed"))?;
    verify_encoded_token(secret, token, now)
}

/// Verifies the encoded token signature and time claims.
fn verify_encoded_token(secret: &str, token: &str, now: i64) -> Result<Claims, McpError> {
    let (body_hex, sig_hex) = token
        .split_once('.')
        .ok_or_else(|| mcp_error(-32000, "MCP authorization failed"))?;
    let body =
        hex::decode(body_hex).map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    let signature =
        hex::decode(sig_hex).map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    mac.update(&body);
    if mac.verify_slice(&signature).is_err() {
        return Err(mcp_error(-32000, "MCP authorization failed"));
    }
    let claims: Claims = serde_json::from_slice(&body)
        .map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    if claims.version != TOKEN_VERSION || now < claims.issued_at || now >= claims.expires_at {
        return Err(mcp_error(-32000, "MCP authorization failed"));
    }
    Ok(claims)
}

/// Checks that every selected Flow came from the discovery catalog.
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

/// Checks that every slash reference names a selected Flow.
fn validate_slash_references(skill: &str, selected: &[McpFlowSelection]) -> Result<(), ApiError> {
    let names: std::collections::HashSet<&str> =
        selected.iter().map(|flow| flow.name.as_str()).collect();
    for word in skill
        .split_whitespace()
        .filter(|word| word.starts_with('/'))
    {
        let reference = word.trim_matches(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '/' | '-' | '_' | '.')
        });
        let Some(reference_name) = reference.strip_prefix('/') else {
            return Err(ApiError::BadRequest(
                "slash references must name selected catalog flows".to_string(),
            ));
        };
        if reference_name.is_empty()
            || !reference_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
            || !names.contains(reference_name)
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

    fn test_claims() -> Claims {
        Claims {
            version: TOKEN_VERSION.to_string(),
            issued_at: 100,
            expires_at: 160,
            principal: "user-1".to_string(),
            workspace: "workspace-1".to_string(),
            system: "system-1".to_string(),
            catalog: "flows".to_string(),
            source: "mcp.discover_flows".to_string(),
            target: "mcp.create_flow".to_string(),
            flows: vec![McpFlowSelection {
                id: "flow-1".to_string(),
                name: "login".to_string(),
            }],
        }
    }

    #[test]
    fn signed_capability_round_trips_without_storage() {
        let token = encode_token("secret", &test_claims()).expect("token encodes");
        let claims = verify_encoded_token("secret", &token, 120).expect("token verifies");
        assert_eq!(claims.principal, "user-1");
        assert_eq!(claims.flows[0].name, "login");
    }

    #[test]
    fn signed_capability_rejects_tampering_and_expiry() {
        let token = encode_token("secret", &test_claims()).expect("token encodes");
        let (body, signature) = token.split_once('.').expect("token format");
        let tampered = format!("{body}0.{signature}");
        assert!(verify_encoded_token("secret", &tampered, 120).is_err());
        assert!(verify_encoded_token("secret", &token, 160).is_err());
    }
}
