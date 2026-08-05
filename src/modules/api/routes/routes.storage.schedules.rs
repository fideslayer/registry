use sea_query::{Alias, Expr, OnConflict, Order, Query};

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::{ApiError, Schedule},
};

const SCHEDULES: &str = "schedules";

fn load_json<Q>(db: &rusqlite::Connection, statement: Q) -> Result<Vec<Schedule>, ApiError>
where
    Q: sea_query_rusqlite::RusqliteBinder,
{
    query_map(db, statement, |row| row.get::<_, String>(0))?
        .into_iter()
        .map(|value| serde_json::from_str(&value).map_err(ApiError::from))
        .collect()
}

fn load_optional_json<Q>(
    db: &rusqlite::Connection,
    statement: Q,
) -> Result<Option<Schedule>, ApiError>
where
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
