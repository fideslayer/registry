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
