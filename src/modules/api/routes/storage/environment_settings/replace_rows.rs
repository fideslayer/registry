use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::service::{ApiError, EnvironmentSettings};
use super::super::json_insert;

/// Replaces stored relational rows with the supplied environments of one workspace.
pub(super) fn replace_environment_rows(
    db: &mut postgres::Client,
    workspace_id: &str,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    // Only this workspace's System rows: other workspaces keep theirs.
    json_insert(
        db,
        Query::delete()
            .from_table(Alias::new("environments"))
            .and_where(Expr::col(Alias::new("system_id")).in_subquery(
                Query::select()
                    .column(Alias::new("id"))
                    .from(Alias::new("systems"))
                    .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
                    .to_owned(),
            ))
            .to_owned(),
    )?;
    // shortcut: a save with no shared rows keeps the stored ones, so a shared list cannot be cleared; add an explicit clear to upgrade.
    if settings.environments.iter().any(|environment| environment.reference.scoped_system_id().is_none()) {
        json_insert(
            db,
            Query::delete()
                .from_table(Alias::new("shared_environments"))
                .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
                .to_owned(),
        )?;
    }
    for environment in &settings.environments {
        let key = environment.reference.key().as_str().to_string();
        let Some(system_id) = environment.reference.scoped_system_id() else {
            json_insert(
                db,
                Query::insert()
                    .into_table(Alias::new("shared_environments"))
                    .columns([
                        Alias::new("workspace_id"),
                        Alias::new("environment_key"),
                        Alias::new("initial_prompt"),
                        Alias::new("created_at"),
                    ])
                    .values_panic([
                        workspace_id.into(),
                        key.into(),
                        environment.prompt.clone().into(),
                        "1970-01-01T00:00:00Z".into(),
                    ])
                    .to_owned(),
            )?;
            continue;
        };
        let system_id = uuid::Uuid::parse_str(system_id).map_err(|_parse_error| {
            ApiError::BadRequest("environment system_id must be a UUID".to_string())
        })?;
        json_insert(
            db,
            Query::insert()
                .into_table(Alias::new("environments"))
                .columns([
                    Alias::new("environment_key"),
                    Alias::new("system_id"),
                    Alias::new("name"),
                    Alias::new("initial_prompt"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    key.clone().into(),
                    system_id.into(),
                    key.into(),
                    environment.prompt.clone().into(),
                    "1970-01-01T00:00:00Z".into(),
                ])
                .to_owned(),
        )?;
    }
    Ok(())
}
