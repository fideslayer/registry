use sea_query::{Alias, Expr, ExprTrait, Func, Order, Query};

use super::systems_repository_projection::{system_from_row, system_id_as_text, system_select, SYSTEMS};
use super::super::systems_route::System;
use crate::modules::api::{
    query::query_map,
    service::{ApiError, AppState},
};

/// Loads all persisted Registry Systems in stable display order.
pub(crate) fn load_systems(state: &AppState) -> Result<Vec<System>, ApiError> {
    state.with_db(|db| {
        query_map(
            db,
            Query::select()
                .expr(system_id_as_text())
                .columns([Alias::new("name"), Alias::new("workspace_id")])
                .from(Alias::new(SYSTEMS))
                .and_where(Expr::col(Alias::new("deleted_at")).is_null())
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
