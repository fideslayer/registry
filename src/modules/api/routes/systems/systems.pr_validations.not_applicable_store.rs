//! Stores one "not applicable" record and sets the commit's `validation` check.
use super::not_applicable_types::NotApplicableRecord;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_check_text::green_not_applicable_body,
    routes_web_app_url::not_applicable_page_link,
    github_app_http::{app_jwt, post_check_body},
    ApiError, AppState,
};

/// Stores the record for one commit. Recording again for the same commit replaces it.
pub(super) fn store(
    db: &mut postgres::Client,
    repository_id: &str,
    system_id: &str,
    record: &NotApplicableRecord,
) -> Result<(), ApiError> {
    let pr_number = i64::try_from(record.pr_number)
        .ok()
        .ok_or_else(|| ApiError::BadRequest("pr_number is too large".to_string()))?;
    db.execute(
        "INSERT INTO pr_not_applicable_records \
         (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (repository_id, pr_number, head_sha) DO UPDATE SET \
         system_id = EXCLUDED.system_id, reason = EXCLUDED.reason, \
         recorded_by = EXCLUDED.recorded_by, recorded_at = EXCLUDED.recorded_at",
        &[
            &repository_id,
            &pr_number,
            &record.head_sha,
            &system_id,
            &record.reason,
            &record.recorded_by,
            &record.recorded_at,
        ],
    )?;
    Ok(())
}

/// Sets the `validation` check of the commit to green. The record is already stored.
pub(super) async fn publish(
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

#[cfg(test)]
#[path = "systems.pr_validations.not_applicable_rules_tests.rs"]
mod rules_tests;

#[cfg(test)]
mod green_check_tests {
    use crate::modules::api::service::github_app_check_text::green_not_applicable_body;

    #[test]
    fn green_check_says_no_flow_applies() {
        let body = green_not_applicable_body("0123456789abcdef0123456789abcdef01234567", "docs only", None);
        assert_eq!(body["name"], "validation");
        assert_eq!(body["conclusion"], "success");
        assert_eq!(body["output"]["summary"], "No FidesLayer flow applies: docs only");
    }
}
