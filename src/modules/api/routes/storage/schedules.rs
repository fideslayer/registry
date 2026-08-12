use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::service::{ApiError, Schedule};

use super::{json_insert, load_json, load_optional_json, SCHEDULES};

/// Loads all schedules ordered by creation time.
pub(crate) fn load_schedules(db: &mut postgres::Client) -> Result<Vec<Schedule>, ApiError> {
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
    db: &mut postgres::Client,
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
    db: &mut postgres::Client,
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

/// Removes one schedule by identifier.
pub(crate) fn delete_schedule(db: &mut postgres::Client, id: &str) -> Result<bool, ApiError> {
    Ok(crate::modules::api::query::execute(
        db,
        Query::delete()
            .from_table(Alias::new(SCHEDULES))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )? > 0)
}
