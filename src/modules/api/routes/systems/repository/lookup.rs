use sea_query::{Alias, Expr, ExprTrait};

use super::systems_repository_projection::{system_from_row, system_select};
use super::super::systems_route::System;
use crate::modules::api::{
    query::query_optional,
    service::{ApiError, AppState},
};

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

/// Loads a persisted System by display name unique within its workspace.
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

/// Parses a persisted System identifier for database predicates.
fn parsed_system_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))
}
