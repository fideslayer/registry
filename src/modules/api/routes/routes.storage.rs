use sea_query::{Alias, Expr, OnConflict, Order, Query};
use serde::de::DeserializeOwned;

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::{ApiError, EnvironmentSettings, Flow, Schedule, StoredRun, Validation},
};

const ENVIRONMENT_SETTINGS_KEY: &str = "environment_settings";
const FLOWS: &str = "flows";
const RUNS: &str = "runs";
const SCHEDULES: &str = "schedules";
const VALIDATIONS: &str = "validations";
const RELEASE_CHECKS: &str = "release_checks";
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

struct ValidationRow {
    id: String,
    data: String,
    created_at: String,
}

/// Loads validations and legacy release checks in one deterministic result.
pub(crate) fn load_validations(db: &rusqlite::Connection) -> Result<Vec<Validation>, ApiError> {
    let mut rows = query_map(
        db,
        Query::select()
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .from(Alias::new(VALIDATIONS))
            .to_owned(),
        |row| {
            Ok(ValidationRow {
                id: row.get(0)?,
                data: row.get(1)?,
                created_at: row.get(2)?,
            })
        },
    )?;
    let legacy_rows = query_map(
        db,
        Query::select()
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .from(Alias::new(RELEASE_CHECKS))
            .to_owned(),
        |row| {
            Ok(ValidationRow {
                id: row.get(0)?,
                data: row.get(1)?,
                created_at: row.get(2)?,
            })
        },
    )?;
    let known_ids = rows
        .iter()
        .map(|row| row.id.clone())
        .collect::<std::collections::HashSet<_>>();
    rows.extend(
        legacy_rows
            .into_iter()
            .filter(|row| !known_ids.contains(&row.id)),
    );
    rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    rows.into_iter()
        .map(|row| serde_json::from_str(&row.data).map_err(ApiError::from))
        .collect()
}

/// Saves a validation in both current and legacy storage tables.
pub(crate) fn save_validation(
    db: &rusqlite::Connection,
    validation: &Validation,
) -> Result<(), ApiError> {
    let data = serde_json::to_string(validation)?;
    for table in [VALIDATIONS, RELEASE_CHECKS] {
        json_insert(
            db,
            Query::insert()
                .into_table(Alias::new(table))
                .columns([
                    Alias::new("id"),
                    Alias::new("data"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    validation.id.clone().into(),
                    data.clone().into(),
                    validation.created_at.clone().into(),
                ])
                .on_conflict(
                    OnConflict::column(Alias::new("id"))
                        .update_columns([Alias::new("data"), Alias::new("created_at")])
                        .to_owned(),
                )
                .to_owned(),
        )?;
    }
    Ok(())
}

/// Loads all schedules ordered by creation time.
pub(crate) fn load_schedules(db: &rusqlite::Connection) -> Result<Vec<Schedule>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(SCHEDULES))
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Loads one schedule by identifier.
pub(crate) fn load_schedule(
    db: &rusqlite::Connection,
    id: &str,
) -> Result<Option<Schedule>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(SCHEDULES))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )
}

/// Saves one schedule with an upsert.
pub(crate) fn save_schedule(
    db: &rusqlite::Connection,
    schedule: &Schedule,
) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(SCHEDULES))
            .columns([
                Alias::new("id"),
                Alias::new("flow_id"),
                Alias::new("data"),
                Alias::new("next_run_at"),
                Alias::new("created_at"),
            ])
            .values_panic([
                schedule.id.clone().into(),
                schedule.flow_id.clone().into(),
                serde_json::to_string(schedule)?.into(),
                schedule.next_run_at.clone().into(),
                schedule.created_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([
                        Alias::new("flow_id"),
                        Alias::new("data"),
                        Alias::new("next_run_at"),
                        Alias::new("created_at"),
                    ])
                    .to_owned(),
            )
            .to_owned(),
    )
}
