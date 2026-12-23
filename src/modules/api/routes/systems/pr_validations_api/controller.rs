use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use super::{service, service::Lookup, PrValidation, PrValidationQuery};
use crate::modules::api::service::github_app_check_body::ENFORCEMENT_OFF_TITLE;
use crate::modules::api::service::{github_app_auth::github_app_config, ApiError, ApiQuery, AppState};

/// Body of an approved verdict that no Run produced because the System turned enforcement off.
/// `repository` names the linked repository whose gate is off, or null when several have it off.
fn enforcement_off_body(repository: Option<&str>) -> serde_json::Value {
    json!({
        "status": "approved",
        "run_id": null,
        "report_url": null,
        "enforcement": "off",
        "repository": repository,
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
        (status = 200, description = "Gate verdict. With enforcement off, `status` is `approved`, `run_id` and `report_url` are null, `enforcement` is `off`, and `repository` names the linked repository whose gate is off (null when several linked repositories have it off).", body = PrValidation),
        (status = 400, description = "Invalid System identifier or commit, or `repository_id` is missing: more than one linked repository has the commit, or more than five linked repositories have no record of it and no single Run decides"),
        (status = 401, description = "GitHub Actions token rejected"),
        (status = 502, description = "GitHub did not answer the pull request lookup for this commit. Try again shortly."),
        (status = 404, description = "Repository not linked to the System, or no Run for the commit. The JSON body carries `reason`.")
    )
)]
pub(crate) async fn get_pr_validation(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    ApiQuery(query): ApiQuery<PrValidationQuery>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let app = github_app_config();
    let body = match service::lookup_commit(&state, &headers, &system_id, &query, app).await? {
        Lookup::Found(validation) => return Ok(Json(validation).into_response()),
        Lookup::NotApplicable(reason) => {
            let validation = PrValidation::not_applicable(reason);
            return Ok(Json(validation).into_response());
        }
        Lookup::NotLinked { repository } => {
            json!({"reason": "repository_not_linked", "repository": repository})
        }
        Lookup::EnforcementOff(repository) => {
            return Ok(Json(enforcement_off_body(repository.as_deref())).into_response())
        }
        Lookup::NoRun => json!({"reason": "no_run"}),
    };
    Ok((StatusCode::NOT_FOUND, Json(body)).into_response())
}
