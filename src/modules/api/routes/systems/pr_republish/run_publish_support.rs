//! A linked Run and the requests that the Run publish tests send.
use std::sync::Arc;

use reqwest::Method;
use serde_json::{json, Value};

use super::link_publish_tests::{check, checks, send, start, Posted};
use crate::modules::api::service::{
    create_stored_run_for_flow, load_flow, AppState, CreateRunOptions, RunGithubContext,
};
use crate::modules::api::service_tests::pr_validations_seed::seed_flow;
use crate::modules::api::service_tests::pr_validations_test_support::{SHA, SYSTEM_ID};

/// Links the repository, then creates a Run of `flow-a` for the head of the pull request.
pub(super) async fn linked_run() -> (Posted, Arc<AppState>, String, String) {
    let (posted, state, base) = start().await;
    let link = json!({"repository": "owner/name"});
    send(&base, Method::PUT, SYSTEM_ID, link).await;
    assert_eq!(checks(&posted).await, [check("no run", SYSTEM_ID)]);
    for id in ["flow-a", "flow-b", "flow-c"] {
        seed_flow(&state, id, SYSTEM_ID);
    }
    let flow = state
        .with_db(|db| load_flow(db, "flow-a"))
        .expect("load")
        .expect("flow");
    let github = RunGithubContext {
        repository_id: "123".to_string(),
        repository: "owner/name".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
        pr_title: None,
    };
    let options = CreateRunOptions {
        environment: None,
        github: Some(github),
    };
    let stored = create_stored_run_for_flow(&state, &flow, options)
        .await
        .expect("run");
    (posted, state, base, stored.run.id)
}

/// Sends one Run request as the workspace owner.
pub(super) async fn request(method: Method, url: String, body: Value) {
    let request = reqwest::Client::new().request(method, url);
    let answer = request.bearer_auth("owner-token").json(&body).send().await;
    let answer = answer.expect("answer");
    let status = answer.status();
    let text = answer.text().await.unwrap_or_default();
    assert!(status.is_success(), "{status} {text}");
}

/// Waits for the background work, then gives the title of each check.
pub(super) async fn titles(posted: &Posted) -> Vec<String> {
    checks(posted)
        .await
        .into_iter()
        .map(|check| check.0)
        .collect()
}

/// One changed area of a plan.
pub(super) fn area(title: &str, flow: Option<&str>) -> Value {
    json!({"kind": "code", "title": title, "files": [format!("{title}.rs")], "flow_id": flow})
}
