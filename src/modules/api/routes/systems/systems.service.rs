use axum::http::{header, HeaderMap};
use chrono::Utc;

use super::systems_route::System;
use crate::modules::api::service::{bearer_token, ApiError, AppState};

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
