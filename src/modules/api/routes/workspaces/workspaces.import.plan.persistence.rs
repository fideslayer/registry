use chrono::Utc;
use sea_query::{Alias, Expr, ExprTrait, Query};

use super::{contracts::StoredWorkspaceImportPlan, super::export::WorkspaceImport};
use crate::modules::api::service::{ApiError, AppState};

/// Persists a pending workspace-import plan.
pub(crate) fn persist_plan(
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

/// Loads a pending workspace-import plan.
pub(crate) fn load_plan(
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

/// Transitions a pending workspace-import plan.
pub(crate) fn transition_plan(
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
