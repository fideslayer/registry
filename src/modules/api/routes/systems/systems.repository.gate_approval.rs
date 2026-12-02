use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{PrGateApproval, System};
use super::systems_repository_lookup::load_system;
use super::systems_repository_projection::{system_from_row, system_id_as_text, SYSTEMS};
use crate::modules::api::{
    query::query_optional,
    service::{ApiError, AppState},
};

/// Sets a persisted System's PR gate rule when one is given, and returns the System.
pub(crate) fn update_system_pr_gate_approval(
    state: &AppState,
    system_id: &str,
    approval: Option<PrGateApproval>,
) -> Result<Option<System>, ApiError> {
    let Some(approval) = approval else {
        return load_system(state, system_id);
    };
    let value = match approval {
        PrGateApproval::AgentResult => "agent_result",
        PrGateApproval::HumanReview => "human_review",
    };
    let system_id = uuid::Uuid::parse_str(system_id)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))?;
    state.with_db(|db| {
        query_optional(
            db,
            Query::update()
                .table(Alias::new(SYSTEMS))
                .value(Alias::new("pr_gate_approval"), value)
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
