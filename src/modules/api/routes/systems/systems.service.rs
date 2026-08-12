use axum::http::{header, HeaderMap};
use chrono::Utc;

use super::systems_route::{CreateSystemRequest, System, UpdateSystemRequest};
use crate::modules::api::service::{
    bearer_token, can_view_system, flows_route_service::access_policy::SystemAction,
    require_system_action, require_workspace_membership, ApiError, AppState,
};

/// Lists persisted Systems visible to the authenticated principal, optionally scoped to a workspace.
pub(crate) async fn list_visible_systems(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: Option<&str>,
) -> Result<Vec<System>, ApiError> {
    let systems = load_systems(state)?;
    let mut visible = Vec::new();
    for system in systems {
        if workspace_id.is_some_and(|workspace_id| workspace_id != system.workspace_id) {
            continue;
        }
        if can_view_system(state, headers, &system.id).await? {
            visible.push(system);
        }
    }
    Ok(visible)
}

/// Loads one persisted System after authorization to view it.
pub(crate) async fn get_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<System, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::ViewSystem).await?;
    load_system(state, system_id)?.ok_or(ApiError::NotFound)
}

/// Validates, authorizes, and persists a newly created System.
pub(crate) async fn create_system(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateSystemRequest,
) -> Result<System, ApiError> {
    let system = system_for_create_request(&request)?;
    require_workspace_membership(state, headers, &system.workspace_id).await?;
    grant_creator_owner(state, headers, &system).await?;
    save_system(state, &system)?;
    Ok(system)
}

/// Validates, authorizes, and updates a persisted System.
pub(crate) async fn update_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    request: UpdateSystemRequest,
) -> Result<System, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::EditSystem).await?;
    let name = required_system_name(&request.name)?;
    update_system_name(state, system_id, &name)?.ok_or(ApiError::NotFound)
}

/// Authorizes and removes one persisted System, returning whether it existed.
pub(crate) async fn delete_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::DeleteSystem).await?;
    delete_system_by_id(state, system_id)
}

/// Constructs a normalized System from a create request before authorization and persistence.
pub(crate) fn system_for_create_request(request: &CreateSystemRequest) -> Result<System, ApiError> {
    let name = request.name.trim();
    let workspace_id = required_workspace_id(&request.workspace_id)?;
    Ok(System {
        id: system_id(name)?,
        name: name.to_string(),
        workspace_id,
    })
}

/// Loads all persisted Registry Systems in stable display order.
pub(crate) fn load_systems(state: &AppState) -> Result<Vec<System>, ApiError> {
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

/// Loads a persisted Registry System by its opaque identifier.
pub(crate) fn load_system(state: &AppState, system_id: &str) -> Result<Option<System>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.query_opt(
            "SELECT id, name, workspace_id FROM systems WHERE id = $1",
            &[&system_id],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??)
}

/// Persists a new Registry System after its Auth Service relationship exists.
pub(crate) fn save_system(state: &AppState, system: &System) -> Result<(), ApiError> {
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
    Ok(())
}

/// Updates a persisted Registry System's display name.
pub(crate) fn update_system_name(
    state: &AppState,
    system_id: &str,
    name: &str,
) -> Result<Option<System>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.query_opt(
            "UPDATE systems SET name = $2 WHERE id = $1 RETURNING id, name, workspace_id",
            &[&system_id, &name],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??)
}

/// Removes one persisted Registry System.
pub(crate) fn delete_system_by_id(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.execute("DELETE FROM systems WHERE id = $1", &[&system_id])
    })? > 0)
}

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

/// Validates a non-empty opaque Workspace identifier.
pub(crate) fn required_workspace_id(value: &str) -> Result<String, ApiError> {
    let workspace_id = value.trim();
    if workspace_id.is_empty() {
        return Err(ApiError::BadRequest("workspace_id is required".to_string()));
    }
    Ok(workspace_id.to_string())
}

/// Validates and normalizes a System display name.
pub(crate) fn required_system_name(value: &str) -> Result<String, ApiError> {
    let name = value.trim();
    system_id(name)?;
    Ok(name.to_string())
}

/// Derives a valid opaque System identifier from a display name.
pub(crate) fn system_id(name: &str) -> Result<String, ApiError> {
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

fn system_from_row(row: &postgres::Row) -> Result<System, postgres::Error> {
    Ok(System {
        id: row.try_get(0)?,
        name: row.try_get(1)?,
        workspace_id: row.try_get(2)?,
    })
}
