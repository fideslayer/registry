use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::System;
use super::systems_repository_gate_approval::{gate_value, plan_value};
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
                    Alias::new("plan_approval"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    system_id.into(),
                    system.name.clone().into(),
                    system.workspace_id.clone().into(),
                    gate_value(system.pr_gate_approval).into(),
                    system.approval_scope.dismisses_stale_approvals().into(),
                    plan_value(system.plan_approval).into(),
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

/// Tombstones a System while retaining its identity and dependent audit records.
pub(crate) fn delete_system_by_id(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    state.with_db(|db| {
        Ok(execute(
            db,
            Query::update()
                .table(Alias::new(SYSTEMS))
                .value(Alias::new("deleted_at"), crate::modules::api::clock::now_rfc3339())
                .and_where(Expr::col(Alias::new("deleted_at")).is_null())
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .to_owned(),
        )? > 0)
    })
}

/// Parses a System identifier used by persistence mutations.
fn parsed_system_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))
}
