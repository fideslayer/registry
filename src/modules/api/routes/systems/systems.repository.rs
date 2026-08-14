use chrono::Utc;

use super::systems_route::System;
use crate::modules::api::service::ApiError;
use crate::modules::api::service::AppState;

/// Loads all persisted Registry Systems in stable display order.
pub(crate) fn load_systems(state: &AppState) -> Result<Vec<System>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.query(
            "SELECT id::text, name, workspace_id FROM systems ORDER BY lower(name), id",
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
            "SELECT id::text, name, workspace_id FROM systems WHERE id = ($1::text)::uuid",
            &[&system_id],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??)
}

/// Loads a persisted Registry System by the display name unique within its workspace.
pub(crate) fn load_system_by_workspace_and_name(
    state: &AppState,
    workspace_id: &str,
    name: &str,
) -> Result<Option<System>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.query_opt(
            "SELECT id, name, workspace_id FROM systems WHERE workspace_id = $1 AND name = $2",
            &[&workspace_id, &name],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??)
}

/// Persists a new Registry System after its Auth Service relationship exists.
pub(crate) fn save_system(state: &AppState, system: &System) -> Result<(), ApiError> {
    let mut db = state.lock_db()?;
    tokio::task::block_in_place(|| {
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (($1::text)::uuid, $2, $3, $4)",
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
            "UPDATE systems SET name = $2 WHERE id = ($1::text)::uuid RETURNING id::text, name, workspace_id",
            &[&system_id, &name],
        )
        .map(|row| row.map(|row| system_from_row(&row)).transpose())
    })??)
}

/// Removes one persisted Registry System.
pub(crate) fn delete_system_by_id(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let mut db = state.lock_db()?;
    Ok(tokio::task::block_in_place(|| {
        db.execute(
            "DELETE FROM systems WHERE id = ($1::text)::uuid",
            &[&system_id],
        )
    })? > 0)
}

fn system_from_row(row: &postgres::Row) -> Result<System, postgres::Error> {
    Ok(System {
        id: row.try_get(0)?,
        name: row.try_get(1)?,
        workspace_id: row.try_get(2)?,
    })
}
