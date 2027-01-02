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
        "flows_passed": 0,
        "flows_total": 0,
        "evidence_satisfied": 0,
        "evidence_required": 0,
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
        (status = 400, description = "Invalid System identifier or commit, or more than one linked repository has the commit and `repository_id` is missing"),
        (status = 401, description = "GitHub Actions token rejected"),
        (status = 404, description = "Repository not linked to the System, or no Run for the commit. The JSON body carries `reason`."),
        (status = 500, description = "The GitHub App setup of the service is wrong, the stored id of the linked repository is not valid, the database could not be read, or Auth Service could not verify the token or check the access of the caller"),
        (status = 503, description = "GitHub could not be asked for the pull request of the commit or for the pull request head, or the token could not be checked")
    )
)]
pub(crate) async fn get_pr_validation(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<PrValidationQuery>,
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
        Lookup::EnforcementOff => return Ok(Json(enforcement_off_body()).into_response()),
        Lookup::NoRun => json!({"reason": "no_run"}),
    };
    Ok((StatusCode::NOT_FOUND, Json(body)).into_response())
}
