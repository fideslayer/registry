use postgres::Client;
use sea_query_postgres::PostgresBinder;
use serde::de::DeserializeOwned;

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::ApiError,
};

/// Defines the `ENVIRONMENT_SETTINGS_KEY` internal constant.
pub(super) const ENVIRONMENT_SETTINGS_KEY: &str = "environment_settings";
/// Defines the `ENTITY_VERSIONS` internal constant.
pub(super) const ENTITY_VERSIONS: &str = "entity_versions";
/// Defines the `FLOWS` internal constant.
pub(super) const FLOWS: &str = "flows";
/// Defines the `RUNS` internal constant.
pub(super) const RUNS: &str = "runs";

/// Defines the `VALIDATIONS` internal constant.
pub(super) const VALIDATIONS: &str = "validations";
/// Defines the `RELEASE_CHECKS` internal constant.
pub(super) const RELEASE_CHECKS: &str = "release_checks";
/// Defines the `REPORTS` internal constant.
pub(super) const REPORTS: &str = "reports";
/// Defines the `SETTINGS` internal constant.
pub(super) const SETTINGS: &str = "settings";

/// Performs the `load_json` internal operation.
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

/// Performs the `load_optional_json` internal operation.
pub(super) fn load_optional_json<T, Q>(db: &mut Client, statement: Q) -> Result<Option<T>, ApiError>
where
    T: DeserializeOwned,
    Q: PostgresBinder,
{
    query_optional(db, statement, |row| row.try_get::<_, String>(0))?
        .map(|value| serde_json::from_str(&value).map_err(ApiError::from))
        .transpose()
}

/// Performs the `json_insert` internal operation.
pub(super) fn json_insert<Q>(db: &mut Client, statement: Q) -> Result<(), ApiError>
where
    Q: PostgresBinder,
{
    execute(db, statement)?;
    Ok(())
}
