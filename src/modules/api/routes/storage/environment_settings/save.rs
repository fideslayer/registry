use sea_query::{Alias, OnConflict, Query};

use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::replace_rows::replace_environment_rows;
use super::super::{json_insert, ENVIRONMENT_SETTINGS_KEY, SETTINGS};

/// Replaces relational environment rows and updates the compatibility projection.
pub(crate) fn save_environment_settings(
    db: &mut postgres::Client,
    workspace_id: &str,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    run_db(|| save_environment_settings_in_worker(db, workspace_id, settings))
}

/// Performs the environment-settings persistence operation.
fn save_environment_settings_in_worker(
    db: &mut postgres::Client,
    workspace_id: &str,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    replace_environment_rows(db, workspace_id, settings)?;
    // The JSON projection holds System rows only: shared rows are per workspace, in their table.
    let system_only = EnvironmentSettings {
        environments: settings
            .environments
            .iter()
            .filter(|environment| environment.reference.scoped_system_id().is_some())
            .cloned()
            .collect(),
    };
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(SETTINGS))
            .columns([Alias::new("key"), Alias::new("data")])
            .values_panic([
                ENVIRONMENT_SETTINGS_KEY.into(),
                serde_json::to_string(&system_only)?.into(),
            ])
            .on_conflict(OnConflict::column(Alias::new("key")).update_column(Alias::new("data")).to_owned())
            .to_owned(),
    )
}
