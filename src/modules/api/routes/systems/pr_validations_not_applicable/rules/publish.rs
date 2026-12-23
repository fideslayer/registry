//! Sets the commit's `validation` check to green for a stored "not applicable" record.
use super::super::not_applicable_types::NotApplicableRecord;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_check_text::green_not_applicable_body,
    routes_web_app_url::not_applicable_page_link,
    github_app_http::{app_jwt, post_check_body},
    ApiError, AppState,
};

/// Sets the `validation` check of the commit to green. The record is already stored.
pub(crate) async fn publish(
    state: &AppState,
    app: &GithubAppConfig,
    record: &NotApplicableRecord,
    repository_id: &str,
    system_id: &str,
) -> Result<(), ApiError> {
    let unposted = || {
        ApiError::Configuration(
            "the record is saved, but the validation check was not updated; call again to retry"
                .to_string(),
        )
    };
    let numeric_id = repository_id.parse::<u64>().ok().ok_or_else(unposted)?;
    let jwt = app_jwt(app).map_err(|error| {
        tracing::warn!(%error, "GitHub App token was not signed");
        unposted()
    })?;
    let link = not_applicable_page_link(
        state,
        system_id,
        &record.repository,
        Some(record.pr_number),
        &record.head_sha,
    );
    let body = green_not_applicable_body(&record.head_sha, &record.reason, link.as_deref());
    post_check_body(
        &state.client,
        &app.api_url,
        &jwt,
        &record.repository,
        numeric_id,
        &body,
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, "not-applicable check was not posted");
        unposted()
    })
}
