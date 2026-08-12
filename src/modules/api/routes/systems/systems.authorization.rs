use axum::http::{header, HeaderMap};

use super::systems_route::System;
use crate::modules::api::service::{bearer_token, ApiError, AppState};

/// Grants the creating principal owner access through Auth Service before persistence.
pub(crate) async fn grant_creator_owner(
    state: &AppState,
    headers: &HeaderMap,
    system: &System,
) -> Result<(), ApiError> {
    let token = bearer_token(headers)?;
    state.settings.user_management.validate_for_startup()?;
    state
        .client
        .post(format!(
            "{}/v1/resources/owner",
            state.settings.user_management.auth_service_url
        ))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .json(&serde_json::json!({
            "resource_type": "system",
            "resource_id": system.id,
            "workspace_id": system.workspace_id,
        }))
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
