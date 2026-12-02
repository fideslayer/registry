use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{PrGateApproval, System};
use super::systems_repository_projection::{system_from_row, system_id_as_text, SYSTEMS};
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
                    Alias::new("created_at"),
                ])
                .values_panic([
                    system_id.into(),
                    system.name.clone().into(),
                    system.workspace_id.clone().into(),
                    crate::modules::api::clock::now_rfc3339().into(),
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
    update_system_column(state, system_id, "name", name)
}

/// Updates a persisted System's PR gate rule.
pub(crate) fn update_system_pr_gate_approval(
    state: &AppState,
    system_id: &str,
    pr_gate_approval: PrGateApproval,
) -> Result<Option<System>, ApiError> {
    let value = match pr_gate_approval {
        PrGateApproval::AgentResult => "agent_result",
        PrGateApproval::HumanReview => "human_review",
    };
    update_system_column(state, system_id, "pr_gate_approval", value)
}

/// Sets one column of a persisted System and returns the System.
fn update_system_column(
    state: &AppState,
    system_id: &str,
    column: &str,
    value: &str,
) -> Result<Option<System>, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    state.with_db(|db| {
        query_optional(
            db,
            Query::update()
                .table(Alias::new(SYSTEMS))
                .value(Alias::new(column), value)
                .and_where(Expr::col(Alias::new("deleted_at")).is_null())
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .returning(Query::returning().exprs([
                    system_id_as_text(),
                    Expr::col(Alias::new("name")),
                    Expr::col(Alias::new("workspace_id")),
                    Expr::col(Alias::new("pr_gate_approval")),
                ]))
                .to_owned(),
            system_from_row,
        )
    })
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
