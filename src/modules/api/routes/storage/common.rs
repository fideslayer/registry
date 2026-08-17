use postgres::Client;
use sea_query_postgres::PostgresBinder;
use serde::de::DeserializeOwned;

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::ApiError,
};

pub(super) const ENVIRONMENT_SETTINGS_KEY: &str = "environment_settings";
pub(super) const FLOWS: &str = "flows";
pub(super) const RUNS: &str = "runs";
pub(super) const SCHEDULES: &str = "schedules";
pub(super) const VALIDATIONS: &str = "validations";
pub(super) const RELEASE_CHECKS: &str = "release_checks";
pub(super) const REPORTS: &str = "reports";
pub(super) const SETTINGS: &str = "settings";

pub(super) fn load_json<T, Q>(db: &mut Client, statement: Q) -> Result<Vec<T>, ApiError>
where
    T: DeserializeOwned,
    Q: PostgresBinder,
{
    query_map(db, statement, |row| row.try_get::<_, String>(0))?
        .into_iter()
        .map(|value| serde_json::from_str(&value).map_err(ApiError::from))
        .collect()
}

pub(super) fn load_optional_json<T, Q>(db: &mut Client, statement: Q) -> Result<Option<T>, ApiError>
where
    T: DeserializeOwned,
    Q: PostgresBinder,
{
    query_optional(db, statement, |row| row.try_get::<_, String>(0))?
        .map(|value| serde_json::from_str(&value).map_err(ApiError::from))
        .transpose()
}

pub(super) fn json_insert<Q>(db: &mut Client, statement: Q) -> Result<(), ApiError>
where
    Q: PostgresBinder,
{
    execute(db, statement)?;
    Ok(())
}
