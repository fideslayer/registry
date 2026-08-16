use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::service::{
    run_db, ApiError, EnvironmentRuntime, EnvironmentSettings, Flow, StoredRun, SystemEnvironment,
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
    let rows = db.query(
        "SELECT e.id, e.system_id::text, s.name, e.initial_prompt, e.site_url, e.runtime, e.access_policy
         FROM environments e JOIN systems s ON s.id = e.system_id ORDER BY e.id",
        &[],
    )?;
    if !rows.is_empty() {
        let environments = rows
            .iter()
            .map(|row| {
                let stored_runtime: String = row.try_get(5)?;
                let runtime = serde_json::from_value::<EnvironmentRuntime>(
                    serde_json::Value::String(stored_runtime.clone()),
                )
                .or_else(|_| serde_json::from_str(&stored_runtime))?;
                let access_policy = row
                    .try_get::<_, Option<String>>(6)?
                    .map(|value| serde_json::from_str(&value))
                    .transpose()?;
                Ok((
                    row.try_get(0)?,
                    SystemEnvironment {
                        system_id: Some(row.try_get(1)?),
                        system_name: Some(row.try_get(2)?),
                        initial_prompt: row.try_get(3)?,
                        site_url: row.try_get(4)?,
                        runtime,
                        access_policy,
                    },
                ))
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

fn runtime_storage_value(runtime: EnvironmentRuntime) -> &'static str {
    match runtime {
        EnvironmentRuntime::Kubernetes => "kubernetes",
        EnvironmentRuntime::Docker => "docker",
        EnvironmentRuntime::Ecs => "ecs",
    }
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
    db.execute("DELETE FROM environments", &[])?;
    for (id, environment) in &settings.environments {
        let system_id = environment.system_id.as_deref().ok_or_else(|| {
            ApiError::BadRequest(format!("environment '{id}' requires system_id"))
        })?;
        let access_policy = environment
            .access_policy
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        db.execute(
            "INSERT INTO environments (id, system_id, name, initial_prompt, site_url, runtime, access_policy, created_at)
             VALUES ($1, ($2::text)::uuid, $3, $4, $5, $6, $7, $8)",
            &[id, &system_id, id, &environment.initial_prompt, &environment.site_url,
              &runtime_storage_value(environment.runtime), &access_policy, &"1970-01-01T00:00:00Z"],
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
