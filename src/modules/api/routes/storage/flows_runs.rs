use sea_query::{Alias, Expr, ExprTrait, JoinType, OnConflict, Order, Query};

use crate::modules::api::service::{
    run_db, ApiError, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings, Flow, StoredRun,
};

use super::{
    json_insert, load_json, load_optional_json, ENVIRONMENT_SETTINGS_KEY, FLOWS, RUNS, SETTINGS,
};

/// Loads all flows ordered by creation time.
pub(crate) fn load_flows(db: &mut postgres::Client) -> Result<Vec<Flow>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(FLOWS))
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Loads one flow by identifier.
pub(crate) fn load_flow(db: &mut postgres::Client, id: &str) -> Result<Option<Flow>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(FLOWS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )
}

/// Saves one flow with an upsert.
pub(crate) fn save_flow(db: &mut postgres::Client, flow: &Flow) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(FLOWS))
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .values_panic([
                flow.id.clone().into(),
                serde_json::to_string(flow)?.into(),
                flow.created_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([Alias::new("data"), Alias::new("created_at")])
                    .to_owned(),
            )
            .to_owned(),
    )
}

/// Loads relational environments, preserving the legacy JSON only before V4 data exists.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| load_environment_settings_in_worker(db))
}

fn load_environment_settings_in_worker(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    let environment_rows: Vec<(String, uuid::Uuid, String, String)> =
        crate::modules::api::query::query_map(
            db,
            Query::select()
                .columns([
                    (Alias::new("environments"), Alias::new("environment_key")),
                    (Alias::new("environments"), Alias::new("system_id")),
                    (Alias::new("systems"), Alias::new("name")),
                    (Alias::new("environments"), Alias::new("initial_prompt")),
                ])
                .from(Alias::new("environments"))
                .join(
                    JoinType::InnerJoin,
                    Alias::new("systems"),
                    Expr::col((Alias::new("systems"), Alias::new("id")))
                        .equals((Alias::new("environments"), Alias::new("system_id"))),
                )
                .order_by(
                    (Alias::new("environments"), Alias::new("system_id")),
                    Order::Asc,
                )
                .order_by(
                    (Alias::new("environments"), Alias::new("environment_key")),
                    Order::Asc,
                )
                .to_owned(),
            |row| {
                Ok((
                    row.try_get(0)?,
                    row.try_get(1)?,
                    row.try_get(2)?,
                    row.try_get(3)?,
                ))
            },
        )?;
    if !environment_rows.is_empty() {
        let environments = environment_rows
            .into_iter()
            .map(|(key, system_id, system_name, prompt)| {
                Ok(DeploymentEnvironment {
                    reference: EnvironmentRef::parse(system_id.to_string(), key)
                        .map_err(ApiError::BadRequest)?,
                    system_name: Some(system_name),
                    prompt,
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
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

/// Replaces relational environment rows and retains a compatibility JSON projection.
pub(crate) fn save_environment_settings(
    db: &mut postgres::Client,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    run_db(|| save_environment_settings_in_worker(db, settings))
}

fn save_environment_settings_in_worker(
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
                    environment.reference.key().as_str().to_string().into(),
                    uuid::Uuid::parse_str(environment.reference.system_id())
                        .map_err(|_parse_error| {
                            ApiError::BadRequest("environment system_id must be a UUID".to_string())
                        })?
                        .into(),
                    environment.reference.key().as_str().to_string().into(),
                    environment.prompt.clone().into(),
                    "1970-01-01T00:00:00Z".into(),
                ])
                .to_owned(),
        )?;
    }
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(SETTINGS))
            .columns([Alias::new("key"), Alias::new("data")])
            .values_panic([
                ENVIRONMENT_SETTINGS_KEY.into(),
                serde_json::to_string(settings)?.into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("key"))
                    .update_column(Alias::new("data"))
                    .to_owned(),
            )
            .to_owned(),
    )
}

/// Loads all stored runs ordered by creation time.
pub(crate) fn load_runs(db: &mut postgres::Client) -> Result<Vec<StoredRun>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUNS))
            .and_where(Expr::col(Alias::new("deleted_at")).is_null())
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Loads one stored run by identifier.
pub(crate) fn load_run(db: &mut postgres::Client, id: &str) -> Result<Option<StoredRun>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUNS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .and_where(Expr::col(Alias::new("deleted_at")).is_null())
            .to_owned(),
    )
}

/// Saves one stored run with an upsert.
pub(crate) fn save_run(db: &mut postgres::Client, run: &StoredRun) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(RUNS))
            .columns([
                Alias::new("id"),
                Alias::new("flow_id"),
                Alias::new("data"),
                Alias::new("created_at"),
                Alias::new("deleted_at"),
            ])
            .values_panic([
                run.run.id.clone().into(),
                run.run.flow_id.clone().into(),
                serde_json::to_string(run)?.into(),
                run.run.created_at.clone().into(),
                run.run.deleted_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([
                        Alias::new("flow_id"),
                        Alias::new("data"),
                        Alias::new("created_at"),
                        Alias::new("deleted_at"),
                    ])
                    .to_owned(),
            )
            .to_owned(),
    )
}
