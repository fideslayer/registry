/// Loads relational environments, preserving the legacy JSON only before V4 data exists.
pub(crate) fn load_environment_settings(
    db: &mut postgres::Client,
) -> Result<EnvironmentSettings, ApiError> {
    run_db(|| load_environment_settings_in_worker(db))
}

/// Performs the `load_environment_settings_in_worker` internal operation.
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
