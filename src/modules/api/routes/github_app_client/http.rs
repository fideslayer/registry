use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use reqwest::header::{HeaderMap, ACCEPT, USER_AGENT};
use serde_json::{json, Value};
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::Span;

use super::github_app_auth::GithubAppConfig;
use super::github_app_check_body::{check_run_body, PendingCheck};
use super::github_app_error::GithubError;
use super::github_app_token::installation_token;

/// Signs the short-lived App JWT with RS256. It is valid for nine minutes.
pub(crate) fn app_jwt(app: &GithubAppConfig) -> Result<String, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    let claims = json!({"iat": now.saturating_sub(60), "exp": now + 540, "iss": app.app_id});
    let key =
        EncodingKey::from_rsa_pem(app.private_key.as_bytes()).map_err(|error| error.to_string())?;
    encode(&Header::new(Algorithm::RS256), &claims, &key).map_err(|error| error.to_string())
}

/// `User-Agent` that GitHub requires on every API request.
const USER_AGENT_VALUE: &str = "fideslayer-registry";

/// Longest time one GitHub REST call may take, the body included.
const GITHUB_CALL_LIMIT: Duration = Duration::from_secs(30);

/// Sends one GitHub REST request with the current W3C trace context and returns its JSON body.
pub(crate) async fn send_json(request: reqwest::RequestBuilder) -> Result<Value, GithubError> {
    send_json_within(request, GITHUB_CALL_LIMIT).await
}

/// Runs `send_json` with a caller-chosen time limit.
async fn send_json_within(
    request: reqwest::RequestBuilder,
    limit: Duration,
) -> Result<Value, GithubError> {
    let mut trace_headers = HeaderMap::new();
    // Deliberate: the W3C traceparent holds only random trace and span ids, no user data.
    crate::telemetry::inject_current_context(&mut trace_headers);
    let (client, built) = request
        .headers(trace_headers)
        .header(USER_AGENT, USER_AGENT_VALUE)
        .header(ACCEPT, "application/vnd.github+json")
        .timeout(limit)
        .build_split();
    let built = built?;
    // The caller's span (pull_request_head or github_app_check_run) declares these fields.
    // A later call in the same span overwrites them, so the span keeps the outcome-deciding call.
    // shortcut: a transport error after an earlier call in the same span keeps that call's status, because a span field cannot be cleared; upgrade with one child span per call.
    let span = Span::current();
    span.record("http.request.method", built.method().as_str());
    let response = client.execute(built).await?;
    span.record(
        "http.response.status_code",
        i64::from(response.status().as_u16()),
    );
    Ok(response.error_for_status()?.json().await?)
}

/// Creates the check run with an installation token that can write checks to the linked repository.
pub(crate) async fn post_check_run(
    client: &reqwest::Client,
    api_url: &str,
    jwt: &str,
    check: &PendingCheck,
) -> Result<(), String> {
    post_check_body(
        client,
        api_url,
        jwt,
        &check.repository,
        check.repository_id,
        &check_run_body(check),
    )
    .await
}

/// Creates a check run from a ready body, with a token scoped to the linked repository.
pub(crate) async fn post_check_body(
    client: &reqwest::Client,
    api_url: &str,
    jwt: &str,
    repository: &str,
    repository_id: u64,
    body: &Value,
) -> Result<(), String> {
    let token = installation_token(
        client,
        api_url,
        jwt,
        repository,
        repository_id,
        json!({"checks": "write"}),
    )
    .await?;
    send_json(
        client
            .post(format!("{api_url}/repos/{repository}/check-runs"))
            .bearer_auth(token)
            .json(body),
    )
    .await?;
    Ok(())
}

/// Tests the time limit against a server that never answers.
#[cfg(test)]
#[path = "http_timeout_tests.rs"]
mod timeout_tests;
