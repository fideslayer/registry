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
        )?;
        Ok(row.map(|row| row.get::<_, String>(0)))
    })
}

#[cfg(test)]
#[path = "systems.pr_validations.not_applicable_read_tests.rs"]
mod tests;
