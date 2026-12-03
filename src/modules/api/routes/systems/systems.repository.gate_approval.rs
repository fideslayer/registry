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
        let mut guard = RollbackUnlessCommitted { db, committed: false };
        let updated = rename_and_set_gate(&mut *guard.db, system_id, name, approval)?;
        guard.db.batch_execute("COMMIT")?;
        guard.committed = true;
        Ok(updated)
    })
}

/// Rolls back an open transaction when it is dropped before a successful commit.
/// This also covers a panic and a failed COMMIT.
struct RollbackUnlessCommitted<'conn> {
    /// Connection whose open transaction this guard rolls back.
    db: &'conn mut postgres::Client,
    /// Set only after COMMIT succeeds.
    committed: bool,
}

impl Drop for RollbackUnlessCommitted<'_> {
    fn drop(&mut self) {
        if !self.committed {
            // The first error wins; a failed rollback status does not replace it.
            let _rollback_status = self.db.batch_execute("ROLLBACK");
        }
    }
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
