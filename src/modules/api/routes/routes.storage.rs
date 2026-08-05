use sea_query::{Alias, Expr, OnConflict, Order, Query};
use serde::de::DeserializeOwned;

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::{ApiError, EnvironmentSettings, Flow, StoredRun},
};

const ENVIRONMENT_SETTINGS_KEY: &str = "environment_settings";
const FLOWS: &str = "flows";
const RUNS: &str = "runs";
const SETTINGS: &str = "settings";

fn load_json<T, Q>(db: &rusqlite::Connection, statement: Q) -> Result<Vec<T>, ApiError>
where
    T: DeserializeOwned,
    Q: sea_query_rusqlite::RusqliteBinder,
{
    query_map(db, statement, |row| row.get::<_, String>(0))?
        .into_iter()
        .map(|value| serde_json::from_str(&value).map_err(ApiError::from))
        .collect()
}

fn load_optional_json<T, Q>(db: &rusqlite::Connection, statement: Q) -> Result<Option<T>, ApiError>
where
    T: DeserializeOwned,
    Q: sea_query_rusqlite::RusqliteBinder,
{
    query_optional(db, statement, |row| row.get::<_, String>(0))?
        .map(|value| serde_json::from_str(&value).map_err(ApiError::from))
        .transpose()
}

fn json_insert<Q>(db: &rusqlite::Connection, statement: Q) -> Result<(), ApiError>
where
    Q: sea_query_rusqlite::RusqliteBinder,
{
    execute(db, statement)?;
    Ok(())
}

/// Loads all flows ordered by creation time.
pub(crate) fn load_flows(db: &rusqlite::Connection) -> Result<Vec<Flow>, ApiError> {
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
pub(crate) fn load_flow(db: &rusqlite::Connection, id: &str) -> Result<Option<Flow>, ApiError> {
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
pub(crate) fn save_flow(db: &rusqlite::Connection, flow: &Flow) -> Result<(), ApiError> {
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

/// Loads shared environment settings.
pub(crate) fn load_environment_settings(
    db: &rusqlite::Connection,
) -> Result<EnvironmentSettings, ApiError> {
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

/// Saves shared environment settings with an upsert.
pub(crate) fn save_environment_settings(
    db: &rusqlite::Connection,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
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
pub(crate) fn load_runs(db: &rusqlite::Connection) -> Result<Vec<StoredRun>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUNS))
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Loads one stored run by identifier.
pub(crate) fn load_run(db: &rusqlite::Connection, id: &str) -> Result<Option<StoredRun>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUNS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )
}

/// Saves one stored run with an upsert.
pub(crate) fn save_run(db: &rusqlite::Connection, run: &StoredRun) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(RUNS))
            .columns([
                Alias::new("id"),
                Alias::new("flow_id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .values_panic([
                run.run.id.clone().into(),
                run.run.flow_id.clone().into(),
                serde_json::to_string(run)?.into(),
                run.run.created_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([
                        Alias::new("flow_id"),
                        Alias::new("data"),
                        Alias::new("created_at"),
                    ])
                    .to_owned(),
            )
            .to_owned(),
    )
}

#[path = "routes.storage.schedules.rs"]
mod schedule_storage;
#[path = "routes.storage.validations.rs"]
mod validation_storage;

pub(crate) use schedule_storage::{load_schedule, load_schedules, save_schedule};
pub(crate) use validation_storage::{load_validations, save_validation};
