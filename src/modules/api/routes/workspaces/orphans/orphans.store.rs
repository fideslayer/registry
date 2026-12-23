use postgres::Client;

use crate::modules::api::service::ApiError;

/// Every Workspace id that any Registry table holds rows for, soft-deleted rows included, in order.
const WORKSPACE_IDS: &str = "SELECT workspace_id FROM systems \
    UNION SELECT workspace_id FROM shared_environments \
    UNION SELECT workspace_id FROM workspace_import_plans \
    UNION SELECT workspace_id FROM workspace_validation_settings \
    ORDER BY 1";

/// The Workspace ids found in the Registry tables.
pub(super) fn stored_workspace_ids(db: &mut Client) -> Result<Vec<String>, ApiError> {
    let rows = db.query(WORKSPACE_IDS, &[])?;
    Ok(rows.iter().map(|row| row.get(0)).collect())
}
