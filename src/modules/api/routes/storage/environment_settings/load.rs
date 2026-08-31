use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::relational_rows::load_relational_environments;
use super::super::{load_optional_json, ENVIRONMENT_SETTINGS_KEY, SETTINGS};

/// Loads relational environments, preserving legacy JSON before V4 data exists.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| load_environment_settings_in_worker(db))
}

/// Performs the relational-first environment-settings read.
fn load_environment_settings_in_worker(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    let environments = load_relational_environments(db)?;
    if !environments.is_empty() {
        return Ok(EnvironmentSettings { environments });
    }
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(SETTINGS))
            .and_where(Expr::col(Alias::new("key")).eq(ENVIRONMENT_SETTINGS_KEY))
            .to_owned(),
    )
    .map(Option::unwrap_or_default)
}
