use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{ApprovalScope, PrGateApproval, System};
use super::systems_repository_mutations::rename_system;
use super::systems_repository_projection::{
    system_from_row, system_returning, system_select, SYSTEMS,
};
use crate::modules::api::{
    query::query_optional,
    service::{parsed_system_id, ApiError, AppState},
};

/// Returns the stored text value of a PR gate rule.
pub(crate) const fn gate_value(approval: PrGateApproval) -> &'static str {
    match approval {
        PrGateApproval::AgentResult => "agent_result",
        PrGateApproval::HumanReview => "human_review",
    }
}

/// Renames a System and sets its PR gate rule, approval scope and enforcement when given, in one
/// transaction. Returns the System before and after the update, or `None` when it does not exist.
/// The before-state is read under the row lock, so no other update lands between the read and the
/// write.
pub(crate) fn update_system_name_and_gate(
    state: &AppState,
    system_id: &str,
    name: &str,
    approval: Option<PrGateApproval>,
    scope: Option<ApprovalScope>,
    enforcement: Option<bool>,
) -> Result<Option<(System, System)>, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    state.with_db(|db| {
        // A transaction dropped before commit rolls back, on error and on panic.
        let mut transaction = db.transaction()?;
        // Locks the row until commit, as the link writes do, so the before-state stays current.
        transaction.query("SELECT 1 FROM systems WHERE id = $1 FOR UPDATE", &[&system_id])?;
        let before = query_optional(
            &mut transaction,
            system_select()
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .to_owned(),
            system_from_row,
        )?;
        let Some(before) = before else {
            return Ok(None);
        };
        let after = rename_and_set(
            &mut transaction,
            system_id,
            name,
            approval,
            scope,
            enforcement,
        )?;
        let Some(after) = after else {
            return Ok(None);
        };
        transaction.commit()?;
        Ok(Some((before, after)))
    })
}

/// Runs the rename and the optional gate and scope updates on one open transaction.
fn rename_and_set(
    db: &mut postgres::Transaction<'_>,
    system_id: uuid::Uuid,
    name: &str,
    approval: Option<PrGateApproval>,
    scope: Option<ApprovalScope>,
    enforcement: Option<bool>,
) -> Result<Option<System>, ApiError> {
    let Some(mut system) = rename_system(db, system_id, name)? else {
        return Ok(None);
    };
    if let Some(approval) = approval {
        system = update_returning(db, system_id, (Alias::new("pr_gate_approval"), gate_value(approval).into()))?
            .unwrap_or(system);
    }
    if let Some(scope) = scope {
        system = update_returning(
            db,
            system_id,
            (Alias::new("dismiss_stale_approvals"), scope.dismisses_stale_approvals().into()),
        )?
        .unwrap_or(system);
    }
    if let Some(enforcement) = enforcement {
        system = update_returning(db, system_id, (Alias::new("pr_gate_enforcement"), enforcement.into()))?
            .unwrap_or(system);
    }
    Ok(Some(system))
}

/// Sets one System column on an open transaction and returns the updated System.
fn update_returning(
    db: &mut postgres::Transaction<'_>,
    system_id: uuid::Uuid,
    value: (Alias, sea_query::Value),
) -> Result<Option<System>, ApiError> {
    query_optional(
        db,
        Query::update()
            .table(Alias::new(SYSTEMS))
            .value(value.0, value.1)
            .and_where(Expr::col(Alias::new("deleted_at")).is_null())
            .and_where(Expr::col(Alias::new("id")).eq(system_id))
            .returning(system_returning())
            .to_owned(),
        system_from_row,
    )
}
