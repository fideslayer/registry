use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::relational_rows::load_relational_environments;

/// Loads relational environments only; the legacy JSON row is never read.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| load_environment_settings_in_worker(db))
}

/// Performs the relational environment-settings read.
fn load_environment_settings_in_worker(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    let environments = load_relational_environments(db)?;
    let mut settings = EnvironmentSettings { environments };
    let deleted_ids: Vec<String> = crate::modules::api::query::query_map(
        db,
        Query::select()
            .expr(Expr::col(Alias::new("id")).cast_as(Alias::new("text")))
            .from(Alias::new("systems"))
            .and_where(Expr::col(Alias::new("deleted_at")).is_not_null())
            .to_owned(),
        |row| row.try_get(0),
    )?;
    settings.environments.retain(|environment| {
        environment
            .reference
            .scoped_system_id()
            .is_none_or(|system_id| !deleted_ids.iter().any(|id| id == system_id))
    });
    Ok(settings)
}
