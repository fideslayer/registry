//! Finds the "not applicable" record that passes a commit, while its workspace still allows it.
use crate::modules::api::service::{
    settings_route::validation_store::load_switch, systems_route::System, ApiError, AppState,
};

/// Reads the reason of the "not applicable" record for one commit of a pull request.
/// The record counts only while its workspace still allows not-applicable validation.
pub(super) fn not_applicable_for(
    state: &AppState,
    system: &System,
    repository_id: &str,
    pr_number: Option<u64>,
    sha: &str,
) -> Result<Option<String>, ApiError> {
    // Only a pull request number from a verified token can match a record.
    let Some(pr_number) = pr_number.and_then(|number| i64::try_from(number).ok()) else {
        return Ok(None);
    };
    state.with_db(|db| {
        if !load_switch(db, &system.workspace_id)? {
            return Ok(None);
        }
        let row = db.query_opt(
            "SELECT reason FROM pr_not_applicable_records \
             WHERE repository_id = $1 AND pr_number = $2 AND head_sha = $3 AND system_id = $4",
            &[&repository_id, &pr_number, &sha, &system.id],
        ).map_err(ApiError::read)?;
        Ok(row.map(|row| row.get::<_, String>(0)))
    })
}

/// Reads the reason of the newest "not applicable" record of an earlier commit of the same pull request.
/// Carries over only for a System that keeps approvals, when the GitHub App confirmed `sha` as PR head.
/// Any Run of the System on this pull request that is newer than the record blocks it; an approved
/// newer Run was already carried over by `earlier_approval`, so what remains there is failed or pending.
pub(super) fn earlier_not_applicable(
    state: &AppState,
    system: &System,
    repository_id: &str,
    pr_number: Option<u64>,
    sha: &str,
    pr_head: Option<&str>,
) -> Result<Option<String>, ApiError> {
    let Some(pr_number) = pr_number.and_then(|number| i64::try_from(number).ok()) else {
        return Ok(None);
    };
    if pr_head != Some(sha) || system.approval_scope.dismisses_stale_approvals() {
        return Ok(None);
    }
    state.with_db(|db| {
        if !load_switch(db, &system.workspace_id)? {
            return Ok(None);
        }
        let row = db.query_opt(
            "SELECT reason, recorded_at FROM pr_not_applicable_records \
             WHERE repository_id = $1 AND pr_number = $2 AND head_sha <> $3 AND system_id = $4 \
             ORDER BY recorded_at DESC LIMIT 1",
            &[&repository_id, &pr_number, &sha, &system.id],
        ).map_err(ApiError::read)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let (reason, recorded_at) = (row.get::<_, String>(0), row.get::<_, String>(1));
        let blocked = db.query_opt(
            "SELECT 1 FROM runs WHERE github_repository_id = $1 AND github_pr_number = $2 \
             AND deleted_at IS NULL AND created_at > $3 AND EXISTS (SELECT 1 FROM flows \
             WHERE flows.id = runs.flow_id AND flows.data::jsonb ->> 'system_id' = $4) LIMIT 1",
            &[&repository_id, &pr_number, &recorded_at, &system.id],
        ).map_err(ApiError::read)?;
        Ok(blocked.is_none().then_some(reason))
    })
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
