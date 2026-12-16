use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{ApprovalScope, PlanApproval, PrGateApproval, System};
use super::systems_repository_mutations::rename_system;
use super::systems_repository_projection::{system_from_row, system_returning, SYSTEMS};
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

/// Returns the stored text value of a plan approval.
pub(crate) const fn plan_value(approval: PlanApproval) -> &'static str {
    match approval {
        PlanApproval::Agent => "agent",
        PlanApproval::Person => "person",
    }
}

/// Renames a System and sets its PR gate rule, approval scope, enforcement and plan approval when given, in one transaction.
pub(crate) fn update_system_name_and_gate(
    state: &AppState,
    system_id: &str,
    name: &str,
    approval: Option<PrGateApproval>,
    scope: Option<ApprovalScope>,
    enforcement: Option<bool>,
    plan: Option<PlanApproval>,
) -> Result<Option<System>, ApiError> {
    let system_id = uuid::Uuid::parse_str(system_id)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))?;
    state.with_db(|db| {
        // A transaction dropped before commit rolls back, on error and on panic.
        let mut transaction = db.transaction()?;
        let updated = rename_and_set(&mut transaction, system_id, name, approval, scope, enforcement, plan)?;
        transaction.commit()?;
        Ok(updated)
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
    plan: Option<PlanApproval>,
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
    if let Some(plan) = plan {
        system = update_returning(db, system_id, (Alias::new("plan_approval"), plan_value(plan).into()))?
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
