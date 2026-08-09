use std::sync::Arc;

use axum::{
    extract::State,
    http::{header, HeaderMap},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{bearer_token, ApiError, AppState};

#[derive(Debug, Deserialize)]
pub(crate) struct CreateSystemRequest {
    pub(crate) name: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct System {
    pub(crate) id: String,
    pub(crate) name: String,
}

/// Persists Registry-owned System data and delegates creator ownership to Auth Service.
pub(crate) async fn create_system(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    let name = request.name.trim();
    let system = System {
        id: system_id(name)?,
        name: name.to_string(),
    };
    {
        let db = state.lock_db()?;
        db.execute(
            "INSERT INTO systems (id, name, created_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![system.id, system.name, Utc::now().to_rfc3339()],
        )?;
    }
    if let Err(error) = grant_creator_owner(&state, &headers, &system).await {
        state
            .lock_db()?
            .execute("DELETE FROM systems WHERE id = ?1", [&system.id])?;
        return Err(error);
    }
    Ok(Json(system))
}

async fn grant_creator_owner(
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
        .json(&serde_json::json!({"resource_type": "system", "resource_id": system.id}))
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

fn system_id(name: &str) -> Result<String, ApiError> {
    let id = name.trim().to_ascii_lowercase().replace(' ', "-");
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(ApiError::BadRequest(
            "name must contain only letters, digits, spaces, or hyphens".to_string(),
        ));
    }
    Ok(id)
}
