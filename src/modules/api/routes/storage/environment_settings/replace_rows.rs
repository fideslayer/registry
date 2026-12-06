use sea_query::{Alias, Query};

use crate::modules::api::service::{ApiError, EnvironmentSettings};
use super::super::json_insert;

/// Replaces stored relational rows with the supplied environments.
pub(super) fn replace_environment_rows(
    db: &mut postgres::Client,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::delete()
            .from_table(Alias::new("environments"))
            .to_owned(),
    )?;
    for environment in &settings.environments {
        let key = environment.reference.key().as_str().to_string();
        let Some(system_id) = environment.reference.scoped_system_id() else {
            return Err(ApiError::BadRequest(
                "shared environments cannot be stored yet".to_string(),
            ));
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
