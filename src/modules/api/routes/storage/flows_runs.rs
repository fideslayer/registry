use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::service::{ApiError, EnvironmentSettings, Flow, StoredRun};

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

/// Removes one flow by identifier.
pub(crate) fn delete_flow(db: &mut postgres::Client, id: &str) -> Result<bool, ApiError> {
    Ok(crate::modules::api::query::execute(
        db,
        Query::delete()
            .from_table(Alias::new(FLOWS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )? > 0)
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

/// Loads shared environment settings.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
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
    db: &mut postgres::Client,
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
pub(crate) fn load_runs(db: &mut postgres::Client) -> Result<Vec<StoredRun>, ApiError> {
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
pub(crate) fn load_run(db: &mut postgres::Client, id: &str) -> Result<Option<StoredRun>, ApiError> {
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
