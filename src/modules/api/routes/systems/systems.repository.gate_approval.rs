use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{PrGateApproval, System};
use super::systems_repository_mutations::rename_system;
use super::systems_repository_projection::{system_from_row, system_id_as_text, SYSTEMS};
use crate::modules::api::{
    query::query_optional,
    service::{ApiError, AppState},
};

/// Returns the stored text value of a PR gate rule.
pub(crate) const fn gate_value(approval: PrGateApproval) -> &'static str {
    match approval {
        PrGateApproval::AgentResult => "agent_result",
        PrGateApproval::HumanReview => "human_review",
    }
}

/// Renames a System and sets its PR gate rule when one is given, in one transaction.
pub(crate) fn update_system_name_and_gate(
    state: &AppState,
    system_id: &str,
    name: &str,
    approval: Option<PrGateApproval>,
) -> Result<Option<System>, ApiError> {
    let system_id = uuid::Uuid::parse_str(system_id)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))?;
    state.with_db(|db| {
        db.batch_execute("BEGIN")?;
        let result = rename_and_set_gate(db, system_id, name, approval);
        if result.is_ok() {
            db.batch_execute("COMMIT")?;
        } else {
            // The first error wins; a failed rollback status does not replace it.
            let _rollback_status = db.batch_execute("ROLLBACK");
        }
        result
    })
}

/// Runs the rename and the gate update on one open transaction.
fn rename_and_set_gate(
    db: &mut postgres::Client,
    system_id: uuid::Uuid,
    name: &str,
    approval: Option<PrGateApproval>,
) -> Result<Option<System>, ApiError> {
    let renamed = rename_system(db, system_id, name)?;
    let Some(approval) = approval else {
        return Ok(renamed);
    };
    if renamed.is_none() {
        return Ok(None);
    }
    query_optional(
        db,
        Query::update()
            .table(Alias::new(SYSTEMS))
            .value(Alias::new("pr_gate_approval"), gate_value(approval))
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
}
