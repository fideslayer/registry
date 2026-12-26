//! The artifacts a plan asks for: checked when the plan is saved and when the result arrives.
use serde_json::Value;

use super::artifact_upload_controller::lookup::load_run_artifacts;

use crate::modules::api::service::{
    ApiError, PlannedArtifact, Run, RunPlan, RunStepResult, StepStatus,
};

/// Rejects a result that lacks a planned artifact of the Flow of the Run. The plan is the one saved
/// on this Run, else the newest one saved on a Run of the same commit.
pub(crate) fn check_planned(
    db: &mut postgres::Client,
    run: &Run,
    steps: &[RunStepResult],
) -> Result<(), ApiError> {
    let row = db
        .query_opt(
            "SELECT p.plan FROM run_plans p JOIN runs r ON r.id = p.run_id JOIN runs me ON me.id = $1 \
             WHERE r.id = me.id OR (r.github_repository_id = me.github_repository_id \
             AND r.github_head_sha = me.github_head_sha) \
             ORDER BY (r.id = me.id) DESC, p.updated_at DESC LIMIT 1",
            &[&run.id],
        )
        .map_err(ApiError::read)?;
    let Some(row) = row else {
        return Ok(());
    };
    let plan: RunPlan =
        serde_json::from_str(&row.get::<_, String>(0)).map_err(ApiError::StoredData)?;
    let planned: Vec<&PlannedArtifact> = plan
        .areas
        .iter()
        .filter(|area| area.flow_id.as_deref() == Some(run.flow_id.as_str()))
        .flat_map(|area| &area.artifacts)
        .collect();
    require_planned(&run.id, &planned, steps, &load_run_artifacts(db, &run.id)?)
}

/// Each planned artifact needs a passed step that cites a matching upload. A step that did not pass
/// is excused only when the result reports a failure.
pub(crate) fn require_planned(
    run_id: &str,
    planned: &[&PlannedArtifact],
    steps: &[RunStepResult],
    uploads: &[Value],
) -> Result<(), ApiError> {
    let failed = steps.iter().any(|step| step.status == StepStatus::Failed);
    let missing: Vec<String> = planned
        .iter()
        .filter(|need| {
            let mut passed = steps
                .iter()
                .filter(|step| step.key == need.step_key && step.status == StepStatus::Passed)
                .peekable();
            if passed.peek().is_none() {
                return !failed;
            }
            !passed.any(|step| {
                uploads.iter().any(|file| {
                    file["kind"] == need.kind.as_str()
                        && file["name"] == need.title.as_str()
                        && file["url"].as_str().is_some_and(|url| step.evidence.iter().any(|cited| cited == url))
                })
            })
        })
        .map(|need| {
            format!(
                "{} `{}` cited by passed step `{}`",
                need.kind.as_str(),
                need.title,
                need.step_key
            )
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(ApiError::BadRequest(format!(
        "the plan asks for artifacts this result does not have: {}. Upload each file with \
         POST /api/v1/runs/{run_id}/artifacts {{\"kind\", \"name\": <the planned title>, \
         \"content_type\", \"data_base64\"}}, then put the returned url in the `evidence` of \
         that passed step and submit again",
        missing.join("; ")
    )))
}

#[cfg(test)]
#[path = "runs.planned_artifacts_tests.rs"]
mod tests;
