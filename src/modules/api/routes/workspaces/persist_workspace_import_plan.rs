/// Performs the `persist_plan` internal operation.
fn persist_plan(
    state: &AppState,
    plan_id: &str,
    workspace_id: &str,
    document: &WorkspaceImport,
    fingerprint: &str,
) -> Result<(), ApiError> {
    let plan_id = uuid::Uuid::parse_str(plan_id)
        .map_err(|error| ApiError::Configuration(format!("invalid generated plan ID: {error}")))?;
    let document = serde_json::to_string(document)?;
    state.with_db(move |db| {
        crate::modules::api::query::execute(
            db,
            Query::insert()
                .into_table(Alias::new("workspace_import_plans"))
                .columns([
                    Alias::new("id"),
                    Alias::new("workspace_id"),
                    Alias::new("document"),
                    Alias::new("fingerprint"),
                    Alias::new("status"),
                ])
                .values_panic([
                    plan_id.into(),
                    workspace_id.into(),
                    Expr::val(document)
                        .cast_as(Alias::new("text"))
                        .cast_as(Alias::new("jsonb")),
                    fingerprint.into(),
                    "pending".into(),
                ])
                .to_owned(),
        )?;
        Ok(())
    })
}

include!("workspaces.import.plan_load_and_transition.rs");
