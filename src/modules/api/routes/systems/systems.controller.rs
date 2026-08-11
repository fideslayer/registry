use std::sync::Arc;

use axum::{
    extract::State,
    http::{header, HeaderMap},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{bearer_token, can_view_system, ApiError, AppState};

#[derive(Debug, Deserialize)]
pub(crate) struct CreateSystemRequest {
    pub(crate) name: String,
    pub(crate) workspace_id: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct System {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) workspace_id: String,
}

/// Lists only persisted Systems that the authenticated principal may view.
pub(crate) async fn list_systems(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<System>>, ApiError> {
    let systems = {
        let mut db = state.lock_db()?;
        tokio::task::block_in_place(|| {
            db.query(
                "SELECT id, name, workspace_id FROM systems ORDER BY lower(name), id",
                &[],
            )
            .map(|rows| {
                rows.iter()
                    .map(|row| {
                        Ok(System {
                            id: row.try_get(0)?,
                            name: row.try_get(1)?,
                            workspace_id: row.try_get(2)?,
                        })
                    })
                    .collect::<Result<Vec<_>, postgres::Error>>()
            })
        })??
    };
    let mut visible = Vec::new();
    for system in systems {
        if can_view_system(&state, &headers, &system.id).await? {
            visible.push(system);
        }
    }
    Ok(Json(visible))
}

/// Persists Registry-owned System data and delegates creator ownership to Auth Service.
pub(crate) async fn create_system(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    let name = request.name.trim();
    let workspace_id = required_workspace_id(&request.workspace_id)?;
    let system = System {
        id: system_id(name)?,
        name: name.to_string(),
        workspace_id,
    };
    {
        let mut db = state.lock_db()?;
        tokio::task::block_in_place(|| {
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
                &[
                    &system.id,
                    &system.name,
                    &system.workspace_id,
                    &Utc::now().to_rfc3339(),
                ],
            )
        })?;
    }
    if let Err(error) = grant_creator_owner(&state, &headers, &system).await {
        let mut db = state.lock_db()?;
        tokio::task::block_in_place(|| {
            db.execute("DELETE FROM systems WHERE id = $1", &[&system.id])
        })?;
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

fn required_workspace_id(value: &str) -> Result<String, ApiError> {
    let workspace_id = value.trim();
    if workspace_id.is_empty() {
        return Err(ApiError::BadRequest("workspace_id is required".to_string()));
    }
    Ok(workspace_id.to_string())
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
