use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::service::{run_db, ApiError, EnvironmentSettings, Flow, StoredRun};

use super::{json_insert, load_json, load_optional_json, FLOWS, RUNS};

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

/// Loads the literal prompt map owned by one Workspace.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
    workspace_id: &str,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| {
        let rows = db.query(
            "SELECT environment_key, prompt FROM workspace_environment_prompts WHERE workspace_id = $1 ORDER BY environment_key",
            &[&workspace_id],
        )?;
        rows.into_iter()
            .map(|row| Ok((row.try_get(0)?, row.try_get(1)?)))
            .collect::<Result<EnvironmentSettings, ApiError>>()
    })
}

/// Replaces the literal prompt map owned by one Workspace.
pub(crate) fn save_environment_settings(
    db: &mut postgres::Client,
    workspace_id: &str,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    run_db(|| {
        let mut transaction = db.transaction()?;
        transaction.execute(
            "DELETE FROM workspace_environment_prompts WHERE workspace_id = $1",
            &[&workspace_id],
        )?;
        for (environment_key, prompt) in settings {
            transaction.execute(
                "INSERT INTO workspace_environment_prompts (workspace_id, environment_key, prompt) VALUES ($1, $2, $3)",
                &[&workspace_id, environment_key, prompt],
            )?;
        }
        transaction.commit()?;
        Ok(())
    })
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
