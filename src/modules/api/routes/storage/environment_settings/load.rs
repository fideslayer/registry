use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings};

use super::relational_rows::load_relational_environments;
use super::super::{load_optional_json, ENVIRONMENT_SETTINGS_KEY, SETTINGS};

/// Loads relational environments, preserving legacy JSON before V4 data exists.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
    workspace_id: &str,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| load_environment_settings_in_worker(db, workspace_id))
}

/// Performs the relational-first environment-settings read.
fn load_environment_settings_in_worker(
    db: &mut postgres::Client,
    workspace_id: &str,
) -> Result<EnvironmentSettings, ApiError> {
    let environments = load_relational_environments(db, workspace_id)?;
    let (shared, system): (Vec<_>, Vec<_>) = environments
        .into_iter()
        .partition(|environment| environment.reference.scoped_system_id().is_none());
    if !system.is_empty() {
        return Ok(EnvironmentSettings {
            environments: [system, shared].concat(),
        });
    }
    let mut settings: EnvironmentSettings = load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(SETTINGS))
            .and_where(Expr::col(Alias::new("key")).eq(ENVIRONMENT_SETTINGS_KEY))
            .to_owned(),
    )
    .map(Option::unwrap_or_default)?;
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
    // Pre-V4 JSON may hold shared entries too; the relational shared rows win.
    settings
        .environments
        .retain(|environment| environment.reference.scoped_system_id().is_some());
    settings.environments.extend(shared);
    Ok(settings)
}
