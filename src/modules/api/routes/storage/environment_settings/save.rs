use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::replace_rows::replace_environment_rows;

/// Replaces one workspace's environment rows. The legacy JSON copy is no longer written.
pub(crate) fn save_environment_settings(
    db: &mut postgres::Client,
    workspace_id: &str,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    run_db(|| replace_environment_rows(db, workspace_id, settings))
}
