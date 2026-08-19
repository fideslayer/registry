use chrono::Utc;
use sea_query::{Alias, Expr, ExprTrait, Func, Order, Query};

use super::systems_route::System;
use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::{ApiError, AppState},
};

/// Defines the `SYSTEMS` internal constant.
const SYSTEMS: &str = "systems";

/// Loads all persisted Registry Systems in stable display order.
pub(crate) fn load_systems(state: &AppState) -> Result<Vec<System>, ApiError> {
    state.with_db(|db| {
        query_map(
            db,
            Query::select()
                .expr(system_id_as_text())
                .columns([Alias::new("name"), Alias::new("workspace_id")])
                .from(Alias::new(SYSTEMS))
                .order_by_expr(
                    Expr::FunctionCall(Func::lower(Expr::col(Alias::new("name")))),
                    Order::Asc,
                )
                .order_by(Alias::new("id"), Order::Asc)
                .to_owned(),
            system_from_row,
        )
    })
}

/// Loads persisted Systems for one Workspace in stable display order.
pub(crate) fn load_systems_for_workspace(
    state: &AppState,
    workspace_id: &str,
) -> Result<Vec<System>, ApiError> {
    state.with_db(|db| {
        query_map(
            db,
            system_select()
                .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
                .order_by_expr(
                    Expr::FunctionCall(Func::lower(Expr::col(Alias::new("name")))),
                    Order::Asc,
                )
                .order_by(Alias::new("id"), Order::Asc)
                .to_owned(),
            system_from_row,
        )
    })
}

/// Loads a persisted Registry System by its opaque identifier.
pub(crate) fn load_system(state: &AppState, system_id: &str) -> Result<Option<System>, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    state.with_db(|db| {
        query_optional(
            db,
            system_select()
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .to_owned(),
            system_from_row,
        )
    })
}

/// Loads a persisted Registry System by the display name unique within its workspace.
pub(crate) fn load_system_by_workspace_and_name(
    state: &AppState,
    workspace_id: &str,
    name: &str,
) -> Result<Option<System>, ApiError> {
    state.with_db(|db| {
        query_optional(
            db,
            system_select()
                .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
                .and_where(Expr::col(Alias::new("name")).eq(name))
                .to_owned(),
            system_from_row,
        )
    })
}

/// Persists a new Registry System after its Auth Service relationship exists.
pub(crate) fn save_system(state: &AppState, system: &System) -> Result<(), ApiError> {
    let system_id = uuid::Uuid::parse_str(&system.id).map_err(|error| {
        ApiError::Configuration(format!("invalid generated System ID: {error}"))
    })?;
    state.with_db(|db| {
        execute(
            db,
            Query::insert()
                .into_table(Alias::new(SYSTEMS))
                .columns([
                    Alias::new("id"),
                    Alias::new("name"),
                    Alias::new("workspace_id"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    system_id.into(),
                    system.name.clone().into(),
                    system.workspace_id.clone().into(),
                    Utc::now().to_rfc3339().into(),
                ])
                .to_owned(),
        )?;
        Ok(())
    })
}

/// Updates a persisted System's display name.
pub(crate) fn update_system_name(
    state: &AppState,
    system_id: &str,
    name: &str,
) -> Result<Option<System>, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    state.with_db(|db| {
        query_optional(
            db,
            Query::update()
                .table(Alias::new(SYSTEMS))
                .value(Alias::new("name"), name)
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .returning(Query::returning().exprs([
                    system_id_as_text(),
                    Expr::col(Alias::new("name")),
                    Expr::col(Alias::new("workspace_id")),
                ]))
                .to_owned(),
            system_from_row,
        )
    })
}

/// Removes one persisted System.
pub(crate) fn delete_system_by_id(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    state.with_db(|db| {
        Ok(execute(
            db,
            Query::delete()
                .from_table(Alias::new(SYSTEMS))
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .to_owned(),
        )? > 0)
    })
}

/// Performs the `system_select` internal operation.
fn system_select() -> sea_query::SelectStatement {
    Query::select()
        .expr(system_id_as_text())
        .columns([Alias::new("name"), Alias::new("workspace_id")])
        .from(Alias::new(SYSTEMS))
        .to_owned()
}

/// Performs the `system_id_as_text` internal operation.
fn system_id_as_text() -> sea_query::SimpleExpr {
    Expr::col(Alias::new("id")).cast_as(Alias::new("text"))
}

/// Performs the `parsed_system_id` internal operation.
fn parsed_system_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))
}

/// Performs the `system_from_row` internal operation.
fn system_from_row(row: &postgres::Row) -> Result<System, postgres::Error> {
    Ok(System {
        id: row.try_get(0)?,
        name: row.try_get(1)?,
        workspace_id: row.try_get(2)?,
    })
}
