use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::System;
use super::systems_repository_gate_approval::gate_value;
use super::systems_repository_projection::{system_from_row, system_returning, SYSTEMS};
use crate::modules::api::{
    query::{execute, query_optional},
    service::{ApiError, AppState},
};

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
                    Alias::new("pr_gate_approval"),
                    Alias::new("dismiss_stale_approvals"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    system_id.into(),
                    system.name.clone().into(),
                    system.workspace_id.clone().into(),
                    gate_value(system.pr_gate_approval).into(),
                    system.approval_scope.dismisses_stale_approvals().into(),
                    crate::modules::api::clock::now_rfc3339().into(),
                ])
                .to_owned(),
        )?;
        Ok(())
    })
}

/// Sets a System's display name on an open connection or transaction.
pub(crate) fn rename_system(
    db: &mut impl postgres::GenericClient,
    system_id: uuid::Uuid,
    name: &str,
) -> Result<Option<System>, ApiError> {
    query_optional(
        db,
        Query::update()
            .table(Alias::new(SYSTEMS))
            .value(Alias::new("name"), name)
            .and_where(Expr::col(Alias::new("deleted_at")).is_null())
            .and_where(Expr::col(Alias::new("id")).eq(system_id))
            .returning(system_returning())
            .to_owned(),
        system_from_row,
    )
}


