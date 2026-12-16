use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::service::{ApiError, RunPlan};

use super::{json_insert, load_json, load_optional_json};

/// The System test plans table, one JSON record per plan.
const RUN_PLANS: &str = "run_plans";

/// Loads one plan of a System by identifier.
pub(crate) fn load_run_plan(
    db: &mut postgres::Client,
    system_id: &str,
    plan_id: &str,
) -> Result<Option<RunPlan>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUN_PLANS))
            .and_where(Expr::col(Alias::new("id")).eq(plan_id))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .to_owned(),
    )
}

/// Loads the plans of one System that name one repository identity and commit, newest first.
pub(crate) fn load_run_plans_for_commit(
    db: &mut postgres::Client,
    system_id: &str,
    repository_id: &str,
    head_sha: &str,
) -> Result<Vec<RunPlan>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUN_PLANS))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .and_where(Expr::col(Alias::new("github_repository_id")).eq(repository_id))
            .and_where(Expr::col(Alias::new("github_head_sha")).eq(head_sha))
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Inserts a plan or replaces its status and data, keyed by the plan identifier.
pub(crate) fn save_run_plan(db: &mut postgres::Client, plan: &RunPlan) -> Result<(), ApiError> {
    let data = serde_json::to_string(plan)?;
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(RUN_PLANS))
            .columns([
                Alias::new("id"),
                Alias::new("system_id"),
                Alias::new("github_repository_id"),
                Alias::new("github_head_sha"),
                Alias::new("status"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .values_panic([
                plan.id.clone().into(),
                plan.system_id.clone().into(),
                plan.github.repository_id.clone().into(),
                plan.github.head_sha.clone().into(),
                plan.status.as_str().into(),
                data.into(),
                plan.created_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([Alias::new("status"), Alias::new("data")])
                    .to_owned(),
            )
            .to_owned(),
    )
}
