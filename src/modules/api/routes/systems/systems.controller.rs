use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{
    bearer_token, can_view_system, flows_route_service::access_policy::SystemAction,
    require_system_action, require_workspace_membership, ApiError, AppState,
};

#[derive(Debug, Deserialize)]
pub(crate) struct CreateSystemRequest {
    pub(crate) name: String,
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateSystemRequest {
    pub(crate) name: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct System {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ListSystemsQuery {
    pub(crate) workspace_id: Option<String>,
}

/// Lists only persisted Systems that the authenticated principal may view.
pub(crate) async fn list_systems(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListSystemsQuery>,
    headers: HeaderMap,
) -> Result<Json<Vec<System>>, ApiError> {
    let systems = load_systems(&state)?;
    let mut visible = Vec::new();
    for system in systems {
        if query
            .workspace_id
            .as_deref()
            .is_some_and(|workspace_id| workspace_id != system.workspace_id)
        {
            continue;
        }
        if can_view_system(&state, &headers, &system.id).await? {
            visible.push(system);
        }
    }
    Ok(Json(visible))
}

/// Reads one persisted System only after Auth Service authorizes its workspace.
pub(crate) async fn get_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<System>, ApiError> {
    require_system_action(&state, &headers, &system_id, SystemAction::ViewSystem).await?;
    load_system(&state, &system_id)?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

/// Persists Registry-owned System data after Auth Service authorizes its workspace.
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

    // This protected Auth Service read is the membership decision for the supplied
    // workspace. It is deliberately before every Registry side effect.
    require_workspace_membership(&state, &headers, &system.workspace_id).await?;

    // The relationship write is also authorized by Auth Service/OpenFGA. Perform it
    // before the local insert so an owner-write failure cannot leave a System behind.
    grant_creator_owner(&state, &headers, &system).await?;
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
    Ok(Json(system))
}

/// Updates one Registry-owned System after Auth Service authorizes its persisted workspace.
pub(crate) async fn update_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    require_system_action(&state, &headers, &system_id, SystemAction::EditSystem).await?;
    let name = required_system_name(&request.name)?;
    let mut db = state.lock_db()?;
    let updated = tokio::task::block_in_place(|| {
        db.query_opt(
            "UPDATE systems SET name = $2 WHERE id = $1 RETURNING id, name, workspace_id",
            &[&system_id, &name],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??;
    updated.map(Json).ok_or(ApiError::NotFound)
}

/// Deletes one Registry-owned System after Auth Service authorizes its persisted workspace.
pub(crate) async fn delete_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    require_system_action(&state, &headers, &system_id, SystemAction::DeleteSystem).await?;
    let mut db = state.lock_db()?;
    let deleted = tokio::task::block_in_place(|| {
        db.execute("DELETE FROM systems WHERE id = $1", &[&system_id])
    })?;
    if deleted == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

fn load_systems(state: &AppState) -> Result<Vec<System>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.query(
            "SELECT id, name, workspace_id FROM systems ORDER BY lower(name), id",
            &[],
        )
        .map(|rows| {
            rows.iter()
                .map(system_from_row)
                .collect::<Result<Vec<_>, postgres::Error>>()
        })
    })??)
}

fn load_system(state: &AppState, system_id: &str) -> Result<Option<System>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.query_opt(
            "SELECT id, name, workspace_id FROM systems WHERE id = $1",
            &[&system_id],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??)
}

fn system_from_row(row: &postgres::Row) -> Result<System, postgres::Error> {
    Ok(System {
        id: row.try_get(0)?,
        name: row.try_get(1)?,
        workspace_id: row.try_get(2)?,
    })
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

fn required_system_name(value: &str) -> Result<String, ApiError> {
    let name = value.trim();
    system_id(name)?;
    Ok(name.to_string())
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
