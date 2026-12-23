//! Stored "not applicable" switch. Writes are guarded by the owner check in `settings_shared_access`.
use super::ApiError;

/// Reads the switch. A missing row means off.
pub(crate) fn load_switch(db: &mut postgres::Client, workspace_id: &str) -> Result<bool, ApiError> {
    let row = db.query_opt(
        "SELECT allow_not_applicable_validation FROM workspace_validation_settings WHERE workspace_id = $1",
        &[&workspace_id],
    ).map_err(ApiError::read)?;
    Ok(row.is_some_and(|row| row.get(0)))
}

/// Writes the switch and who changed it.
pub(crate) fn save_switch(
    db: &mut postgres::Client,
    workspace_id: &str,
    allow: bool,
    actor: &str,
) -> Result<(), ApiError> {
    let now = crate::modules::api::clock::now_rfc3339();
    db.execute(
        "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (workspace_id) DO UPDATE SET allow_not_applicable_validation = EXCLUDED.allow_not_applicable_validation, \
         updated_by = EXCLUDED.updated_by, updated_at = EXCLUDED.updated_at",
        &[&workspace_id, &allow, &actor, &now],
    )?;
    Ok(())
}
