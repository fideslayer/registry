use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::relational_rows::load_relational_environments;

/// Loads one workspace's environment settings from the relational rows only.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
    workspace_id: &str,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| {
        Ok(EnvironmentSettings {
            environments: load_relational_environments(db, workspace_id)?,
        })
    })
}
