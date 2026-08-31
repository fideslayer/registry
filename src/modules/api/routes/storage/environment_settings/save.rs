use sea_query::{Alias, OnConflict, Query};

use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::replace_rows::replace_environment_rows;
use super::super::{json_insert, ENVIRONMENT_SETTINGS_KEY, SETTINGS};

/// Replaces relational environment rows and updates the compatibility projection.
pub(crate) fn save_environment_settings(
    db: &mut postgres::Client,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    run_db(|| save_environment_settings_in_worker(db, settings))
}

/// Performs the environment-settings persistence operation.
fn save_environment_settings_in_worker(
    db: &mut postgres::Client,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    replace_environment_rows(db, settings)?;
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(SETTINGS))
            .columns([Alias::new("key"), Alias::new("data")])
            .values_panic([
                ENVIRONMENT_SETTINGS_KEY.into(),
                serde_json::to_string(settings)?.into(),
            ])
            .on_conflict(OnConflict::column(Alias::new("key")).update_column(Alias::new("data")).to_owned())
            .to_owned(),
    )
}
