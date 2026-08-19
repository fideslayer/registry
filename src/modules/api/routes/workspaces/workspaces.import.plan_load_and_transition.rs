/// Performs the `load_plan` internal operation.
pub(super) fn load_plan(
    state: &AppState,
    plan_id: &str,
    workspace_id: &str,
) -> Result<StoredWorkspaceImportPlan, ApiError> {
    let plan_id = uuid::Uuid::parse_str(plan_id).map_err(|_parse_error| ApiError::NotFound)?;
    state.with_db(move |db| {
        let row = crate::modules::api::query::query_optional(
            db,
            Query::select()
                .expr_as(
                    Expr::col(Alias::new("document")).cast_as(Alias::new("text")),
                    Alias::new("document"),
                )
                .columns([Alias::new("fingerprint"), Alias::new("status")])
                .from(Alias::new("workspace_import_plans"))
                .and_where(Expr::col(Alias::new("id")).eq(plan_id))
                .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
                .to_owned(),
            |row| {
                Ok((
                    row.try_get::<_, String>("document")?,
                    row.try_get("fingerprint")?,
                    row.try_get("status")?,
                ))
            },
        )?
        .ok_or(ApiError::NotFound)?;
        Ok(StoredWorkspaceImportPlan {
            document: serde_json::from_str(&row.0)?,
            fingerprint: row.1,
            status: row.2,
        })
    })
}

/// Performs the `transition_plan` internal operation.
pub(super) fn transition_plan(
    state: &AppState,
    plan_id: &str,
    workspace_id: &str,
    from: &str,
    to: &str,
) -> Result<(), ApiError> {
    let plan_id = uuid::Uuid::parse_str(plan_id).map_err(|_parse_error| ApiError::NotFound)?;
    let decided_at = matches!(to, "applied" | "denied").then(|| Utc::now().to_rfc3339());
    let updated = state.with_db(move |db| {
        let mut statement = Query::update();
        statement
            .table(Alias::new("workspace_import_plans"))
            .value(Alias::new("status"), to)
            .and_where(Expr::col(Alias::new("id")).eq(plan_id))
            .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
            .and_where(Expr::col(Alias::new("status")).eq(from));
        if let Some(decided_at) = decided_at {
            statement.value(
                Alias::new("decided_at"),
                Expr::val(decided_at)
                    .cast_as(Alias::new("text"))
                    .cast_as(Alias::new("timestamptz")),
            );
        }
        crate::modules::api::query::execute(db, statement)
    })?;
    if updated == 1 {
        Ok(())
    } else {
        Err(ApiError::Conflict(
            "import plan is no longer pending".to_string(),
        ))
    }
}
