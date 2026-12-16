use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{ApprovalScope, PlanApproval, PrGateApproval, System};

/// Defines the `SYSTEMS` internal constant.
pub(super) const SYSTEMS: &str = "systems";

/// Builds the common System read projection.
pub(super) fn system_select() -> sea_query::SelectStatement {
    Query::select()
        .expr(system_id_as_text())
        .columns([
            Alias::new("name"),
            Alias::new("workspace_id"),
            Alias::new("pr_gate_approval"),
            Alias::new("dismiss_stale_approvals"),
            Alias::new("pr_gate_enforcement"),
            Alias::new("plan_approval"),
        ])
        .from(Alias::new(SYSTEMS))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .to_owned()
}

/// Returns the System columns that an update returns, in `system_from_row` order.
pub(super) fn system_returning() -> sea_query::ReturningClause {
    Query::returning().exprs([
        system_id_as_text(),
        Expr::col(Alias::new("name")),
        Expr::col(Alias::new("workspace_id")),
        Expr::col(Alias::new("pr_gate_approval")),
        Expr::col(Alias::new("dismiss_stale_approvals")),
        Expr::col(Alias::new("pr_gate_enforcement")),
        Expr::col(Alias::new("plan_approval")),
    ])
}

/// Selects a System identifier as text for public API projection.
pub(super) fn system_id_as_text() -> sea_query::SimpleExpr {
    Expr::col(Alias::new("id")).cast_as(Alias::new("text"))
}

/// Maps a System read projection into its typed contract.
pub(super) fn system_from_row(row: &postgres::Row) -> Result<System, postgres::Error> {
    Ok(System {
        id: row.try_get(0)?,
        name: row.try_get(1)?,
        workspace_id: row.try_get(2)?,
        pr_gate_approval: match row.try_get::<_, String>(3)?.as_str() {
            "human_review" => PrGateApproval::HumanReview,
            _ => PrGateApproval::AgentResult,
        },
        approval_scope: ApprovalScope::from_dismisses_stale_approvals(row.try_get(4)?),
        pr_gate_enforcement: row.try_get(5)?,
        plan_approval: match row.try_get::<_, String>(6)?.as_str() {
            "person" => PlanApproval::Person,
            _ => PlanApproval::Agent,
        },
    })
}
