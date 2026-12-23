use sea_query::{Alias, OnConflict, Query};

use crate::modules::api::{
    query::query_map,
    service::{ApiError, RunSuite},
};

use super::{json_insert, RUN_SUITES};

/// Defines the `RunSuiteRow` internal type.
struct RunSuiteRow {
    /// Holds the `data` value.
    data: String,
}

/// Loads Run Suites in descending creation order.
pub(crate) fn load_run_suites(db: &mut postgres::Client) -> Result<Vec<RunSuite>, ApiError> {
    let rows = query_map(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(RUN_SUITES))
            .order_by(Alias::new("created_at"), sea_query::Order::Desc)
            .to_owned(),
        |row| {
            Ok(RunSuiteRow {
                data: row.try_get(0)?,
            })
        },
    )?;
    rows.into_iter()
        .map(|row| serde_json::from_str(&row.data).map_err(ApiError::StoredData))
        .collect()
}

/// Saves one Run Suite.
pub(crate) fn save_run_suite(
    db: &mut postgres::Client,
    run_suite: &RunSuite,
) -> Result<(), ApiError> {
    let data = serde_json::to_string(run_suite)?;
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(RUN_SUITES))
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .values_panic([
                run_suite.id.clone().into(),
                data.into(),
                run_suite.created_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([Alias::new("data"), Alias::new("created_at")])
                    .to_owned(),
            )
            .to_owned(),
    )?;
    Ok(())
}
