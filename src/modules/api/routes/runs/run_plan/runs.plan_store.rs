use crate::modules::api::service::{ApiError, RunPlan};

/// Loads the saved plan of a Run; `None` while the agent has not saved one.
pub(crate) fn load_plan(db: &mut postgres::Client, run_id: &str) -> Result<Option<RunPlan>, ApiError> {
    let row = db.query_opt("SELECT plan FROM run_plans WHERE run_id = $1", &[&run_id]).map_err(ApiError::read)?;
    row.map(|row| serde_json::from_str::<RunPlan>(&row.get::<_, String>(0)).map_err(ApiError::StoredData))
        .transpose()
}

/// Saves the plan of a Run; saving again replaces it.
pub(crate) fn save_plan(
    db: &mut postgres::Client,
    run_id: &str,
    plan: &RunPlan,
    now: &str,
) -> Result<(), ApiError> {
    db.execute(
        "INSERT INTO run_plans (run_id, plan, updated_at) VALUES ($1, $2, $3) \
         ON CONFLICT (run_id) DO UPDATE SET plan = EXCLUDED.plan, updated_at = EXCLUDED.updated_at",
        &[&run_id, &serde_json::to_string(plan)?, &now],
    )?;
    Ok(())
}
