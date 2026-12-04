use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::systems_route::{PrGateApproval, System};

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
        ])
        .from(Alias::new(SYSTEMS))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .to_owned()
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
    })
}
