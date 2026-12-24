//! Setup and reads for the verdicts that GitHub decides above the search limit.
use super::super::github_mock::{github_app, github_app_seen};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    systems_service::pr_validations::{
        service::{lookup_commit, Lookup},
        PrValidationQuery,
    },
    AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{SHA, SYSTEM_ID};
use axum::http::{header::AUTHORIZATION, HeaderMap};

pub(super) const EARLIER: &str = "1111111111111111111111111111111111111111";

/// Runs one statement on the database.
pub(super) fn sql(state: &AppState, statement: &str) {
    state
        .with_db(|db| Ok(db.batch_execute(statement)?))
        .expect("statement");
}

/// Makes these repositories keep the approvals of earlier commits.
pub(super) fn keep_approvals(state: &AppState, ids: &str) {
    sql(state, &format!("UPDATE system_github_repositories SET dismiss_stale_approvals = FALSE WHERE github_repository_id IN ({ids})"));
}

/// Reads the verdict of the commit as a user: the Run id, `no_run`, the not-applicable reason, or the refusal text.
pub(super) async fn read(state: &AppState, app: &'static GithubAppConfig) -> String {
    read_repository(state, app, None).await
}

/// A GitHub that accepts no connection, so no request to it ever gets an answer.
pub(super) async fn silent_github() -> &'static GithubAppConfig {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    Box::leak(Box::new(listener));
    let private_key = github_app(None).await.private_key.clone();
    Box::leak(Box::new(GithubAppConfig {
        app_id: "1".to_string(),
        private_key,
        api_url: format!("http://{address}"),
    }))
}

/// Reads the verdict of the commit for one repository id, or for every linked repository when `None`.
pub(super) async fn read_repository(
    state: &AppState,
    app: &'static GithubAppConfig,
    repository_id: Option<&str>,
) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: repository_id.map(str::to_string),
    };
    match lookup_commit(state, &headers, SYSTEM_ID, &query, Some(app)).await {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(Lookup::NotApplicable(reason)) => reason,
        Ok(_) => "other".to_string(),
        Err(error) => error.to_string(),
    }
}

/// Reads with a fake GitHub that has open pull request 7 with this head in every repository.
/// Gives the answer and the number of GitHub requests.
pub(super) async fn read_counted(state: &AppState) -> (String, usize) {
    let (app, seen) = github_app_seen(Some(SHA)).await;
    let answer = read(state, app).await;
    let requests = seen.lock().unwrap().len();
    (answer, requests)
}
