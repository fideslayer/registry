use crate::modules::api::service::miss_types::MissReport;
use crate::modules::api::service::{ApiError, AppState};

/// Saves a report, replacing the stored copy with the same id.
pub(super) fn save(state: &AppState, report: &MissReport) -> Result<(), ApiError> {
    let data = serde_json::to_string(report)?;
    state.with_db(|db| {
        db.execute(
            "INSERT INTO miss_reports (id, system_id, data, created_at) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (id) DO UPDATE SET data = EXCLUDED.data",
            &[&report.id, &report.system_id, &data, &report.created_at],
        )?;
        Ok(())
    })
}

/// Loads one report of a System.
pub(super) fn load(state: &AppState, system_id: &str, id: &str) -> Result<MissReport, ApiError> {
    let rows = state.with_db(|db| {
        db.query(
            "SELECT data FROM miss_reports WHERE system_id = $1 AND id = $2",
            &[&system_id, &id],
        )
        .map_err(ApiError::read)
    })?;
    let row = rows.first().ok_or(ApiError::NotFound)?;
    Ok(serde_json::from_str(&row.get::<_, String>(0))?)
}

/// Lists the reports of a System, newest first.
pub(super) fn list(state: &AppState, system_id: &str) -> Result<Vec<MissReport>, ApiError> {
    let rows = state.with_db(|db| {
        db.query(
            "SELECT data FROM miss_reports WHERE system_id = $1 ORDER BY created_at DESC, id DESC",
            &[&system_id],
        )
        .map_err(ApiError::read)
    })?;
    rows.iter()
        .map(|row| Ok(serde_json::from_str(&row.get::<_, String>(0))?))
        .collect()
}
