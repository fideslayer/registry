use axum::http::{HeaderMap, HeaderValue};

use super::{
    flow_catalog_hash, gateway_principal, mint_token, AppState, Claims, Flow, McpFlowSelection,
    TOKEN_TTL_SECONDS, TOKEN_VERSION,
};

/// Mints the discovery capability for the authenticated Gateway list request.
pub(crate) fn discovery_headers(
    state: &AppState,
    headers: &HeaderMap,
    flows: &[Flow],
) -> Option<(HeaderValue, HeaderValue)> {
    let principal = gateway_principal(state, headers).ok()?;
    let now = crate::modules::api::clock::now_unix();
    let expires_at = now + TOKEN_TTL_SECONDS;
    let capability_token = mint_token(
        state,
        &Claims {
            version: TOKEN_VERSION.to_string(),
            issued_at: now,
            expires_at,
            principal: principal.user_id,
            workspace: principal.workspace_id,
            catalog: "flows".to_string(),
            source: "registry.list_flows".to_string(),
            target: "registry.create_flow_after_discovery".to_string(),
            flows: flow_catalog_hash(
                &flows
                    .iter()
                    .map(|flow| McpFlowSelection {
                        id: flow.id.clone(),
                        name: flow.name.clone(),
                    })
                    .collect::<Vec<_>>(),
            ),
        },
    )
    .ok()?;
    Some((
        HeaderValue::try_from(capability_token).ok()?,
        HeaderValue::from_str(&expires_at.to_string()).ok()?,
    ))
}
