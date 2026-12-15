use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use super::{service, service::Lookup, PrValidation, PrValidationQuery};
use crate::modules::api::service::github_app_check_body::ENFORCEMENT_OFF_TITLE;
use crate::modules::api::service::{github_app_auth::github_app_config, ApiError, AppState};

/// Body of an approved verdict that no Run produced because the System turned enforcement off.
fn enforcement_off_body() -> serde_json::Value {
    json!({
        "status": "approved",
        "run_id": null,
        "report_url": null,
        "enforcement": "off",
        "title": ENFORCEMENT_OFF_TITLE,
    })
}

/// Reads the gate verdict of the System's newest Run per Flow for one commit of the verified repository.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/pr-validations",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        PrValidationQuery
    ),
    responses(
        (status = 200, description = "Gate verdict. With enforcement off, `status` is `approved`, `run_id` and `report_url` are null and `enforcement` is `off`.", body = PrValidation),
        (status = 400, description = "Invalid System identifier or commit"),
        (status = 401, description = "GitHub Actions token rejected"),
        (status = 404, description = "Repository not linked to the System, or no Run for the commit. The JSON body carries `reason`.")
    )
)]
pub(crate) async fn get_pr_validation(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<PrValidationQuery>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let (status, body) =
        read_pr_validation(&state, &headers, &system_id, query.sha.as_deref()).await?;
    Ok((status, Json(body)).into_response())
}

/// Reads the gate verdict for one commit. Returns the HTTP status and the JSON body.
pub(crate) async fn read_pr_validation(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: Option<&str>,
) -> Result<(StatusCode, serde_json::Value), ApiError> {
    let app = github_app_config();
    let lookup = service::lookup(state, headers, system_id, sha, app).await?;
    Ok(match lookup {
        Lookup::Found(validation) => (StatusCode::OK, to_json(&validation)?),
        Lookup::NotApplicable(reason) => (StatusCode::OK, to_json(&PrValidation::not_applicable(reason))?),
        Lookup::NotLinked { repository } => (
            StatusCode::NOT_FOUND,
            json!({"reason": "repository_not_linked", "repository": repository}),
        ),
        Lookup::EnforcementOff => (StatusCode::OK, enforcement_off_body()),
        Lookup::NoRun => (StatusCode::NOT_FOUND, json!({"reason": "no_run"})),
    })
}

/// Serializes a response value. A failure is an internal error, never an empty body.
fn to_json<T: serde::Serialize>(value: &T) -> Result<serde_json::Value, ApiError> {
    serde_json::to_value(value).map_err(|error| ApiError::Internal(error.to_string()))
}
