use sea_query::{Alias, Expr, ExprTrait, JoinType, OnConflict, Order, Query};

use crate::modules::api::{
    query::{execute, query_map},
    service::{
        run_db, ApiError, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings, Flow,
        StoredRun,
    },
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
    let environments_table = Alias::new("environments");
    let systems_table = Alias::new("systems");
    let rows = query_map(
        db,
        Query::select()
            .column((environments_table.clone(), Alias::new("environment_key")))
            .column((environments_table.clone(), Alias::new("system_id")))
            .column((systems_table.clone(), Alias::new("name")))
            .column((environments_table.clone(), Alias::new("initial_prompt")))
            .from_as(Alias::new("environments"), environments_table.clone())
            .join_as(
                JoinType::InnerJoin,
                Alias::new("systems"),
                systems_table.clone(),
                Expr::col((environments_table.clone(), Alias::new("system_id")))
                    .equals((systems_table.clone(), Alias::new("id"))),
            )
            .order_by(
                (environments_table.clone(), Alias::new("system_id")),
                Order::Asc,
            )
            .order_by(
                (environments_table, Alias::new("environment_key")),
                Order::Asc,
            )
            .to_owned(),
        |row| {
            Ok((
                row.try_get::<_, String>(0)?,
                row.try_get::<_, uuid::Uuid>(1)?.to_string(),
                row.try_get::<_, String>(2)?,
                row.try_get::<_, String>(3)?,
            ))
        },
    )?;
    if !rows.is_empty() {
        let environments = rows
            .into_iter()
            .map(|(environment_key, system_id, system_name, prompt)| {
                Ok(DeploymentEnvironment {
                    reference: EnvironmentRef::parse(system_id, environment_key)
                        .map_err(ApiError::BadRequest)?,
                    system_name: Some(system_name),
                    prompt,
                })
            })
            .collect::<Result<_, ApiError>>()?;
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
    execute(
        db,
        Query::delete()
            .from_table(Alias::new("environments"))
            .to_owned(),
    )?;
    for environment in &settings.environments {
        let system_id = uuid::Uuid::parse_str(environment.reference.system_id())
            .map_err(|_| ApiError::BadRequest("system_id must be a UUID".to_string()))?;
        execute(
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
                    environment.reference.key().as_str().into(),
                    system_id.into(),
                    environment.reference.key().as_str().into(),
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
