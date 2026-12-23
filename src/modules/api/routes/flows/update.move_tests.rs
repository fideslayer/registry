//! Moves a Flow between Systems, with its Runs, conflicts and permissions.
use std::{sync::mpsc, thread, time::Duration};

use axum::http::{header::AUTHORIZATION, HeaderMap};
use serde_json::{json, Value};

use super::{authorize_move, load_flow, save_update};
use crate::modules::api::service::{
    create_stored_run_for_flow,
    systems_service::pr_validations::service::{commit_verdict, Lookup},
    ApiError, AppState, CreateRunOptions, EnvironmentRef, Flow,
};
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, OTHER_SYSTEM_ID, SHA, SYSTEM_ID,
};

/// Runs statements on the database.
fn sql(state: &AppState, statement: &str) {
    state
        .with_db(|db| Ok(db.batch_execute(statement)?))
        .expect("statement");
}

/// Inserts a Flow with the tag `email`.
fn seed_flow(state: &AppState, id: &str, system_id: &str) {
    let data = json!({"id": id, "system_id": system_id, "name": "Checkout", "instructions": "Verify checkout", "tags": ["email"], "created_at": "2026-12-01T00:00:00Z"});
    sql(state, &format!("INSERT INTO flows (id, data, created_at) VALUES ('{id}', '{data}', '2026-12-01')"));
}

/// Loads the Flow `flow-1`.
fn stored_flow(state: &AppState) -> Flow {
    state
        .with_db(|db| load_flow(db, "flow-1"))
        .expect("load")
        .expect("flow")
}

/// Reads the System of `flow-1`.
fn owner(state: &AppState) -> String {
    stored_flow(state).system_id.unwrap_or_default()
}

/// Moves the Flow `flow-1` and gives the refusal text, or `moved`.
async fn move_to(state: &AppState, token: &str, target: &str) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, format!("Bearer {token}").parse().unwrap());
    let mut flow = stored_flow(state);
    let source = owner(state);
    let result = match authorize_move(state, &headers, &mut flow, Some(target)).await {
        Ok(()) => state.with_db(|db| save_update(db, &source, &flow)),
        Err(error) => Err(error),
    };
    result.map_or_else(|error| error.to_string(), |()| "moved".to_string())
}

/// Reads the verdict of the commit in one System: the Run id or `no_run`.
fn verdict(state: &AppState, system_id: &str) -> String {
    match commit_verdict(state, system_id, "owner/name", "123", SHA, Some(7), Some(SHA)) {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(_) => "other".to_string(),
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_flow_moves_and_returns_with_the_verdict_of_its_run() {
    let (state, _base) = fixture().await;
    seed_flow(&state, "flow-1", SYSTEM_ID);
    for system_id in [SYSTEM_ID, OTHER_SYSTEM_ID] {
        sql(&state, &format!("INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) VALUES ('{system_id}', '123', 'owner/name', 'now')"));
    }
    let run = json!({"id": "run-1", "flow_id": "flow-1", "status": "done", "review_decision": "pass", "created_at": "2026-12-01T00:00:00Z", "environment": {"system_id": SYSTEM_ID, "key": "staging"}});
    sql(&state, &format!("INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-1', 'flow-1', '{run}', '2026-12-01T00:00:00Z', '123', 'owner/name', 7, '{SHA}')"));
    let verdicts = || [verdict(&state, SYSTEM_ID), verdict(&state, OTHER_SYSTEM_ID)];
    assert_eq!(verdicts(), ["run-1", "no_run"]);
    assert_eq!(move_to(&state, "allowed", OTHER_SYSTEM_ID).await, "moved");
    assert_eq!(verdicts(), ["no_run", "run-1"]);
    assert_eq!(move_to(&state, "allowed", SYSTEM_ID).await, "moved");
    assert_eq!(verdicts(), ["run-1", "no_run"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_move_needs_permission_on_an_active_target_in_the_same_workspace() {
    let (state, _base) = fixture().await;
    seed_flow(&state, "flow-1", SYSTEM_ID);
    let denied = move_to(&state, "source-only", OTHER_SYSTEM_ID).await;
    assert_eq!(denied, ApiError::Forbidden.to_string());
    let elsewhere = format!("UPDATE systems SET workspace_id = 'workspace-two' WHERE id = '{OTHER_SYSTEM_ID}'");
    sql(&state, &elsewhere);
    let refused = move_to(&state, "allowed", OTHER_SYSTEM_ID).await;
    assert!(refused.contains("same workspace"), "{refused}");
    let delete = format!("UPDATE systems SET workspace_id = 'workspace-main', deleted_at = 'now' WHERE id = '{OTHER_SYSTEM_ID}'");
    sql(&state, &delete);
    let deleted = move_to(&state, "allowed", OTHER_SYSTEM_ID).await;
    assert_eq!(deleted, ApiError::Forbidden.to_string());
    assert_eq!(owner(&state), SYSTEM_ID);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conflict_names_its_cause_and_moves_nothing() {
    let (state, _base) = fixture().await;
    seed_flow(&state, "flow-1", SYSTEM_ID);
    seed_flow(&state, "flow-same", OTHER_SYSTEM_ID);
    let run = json!({"id": "run-open", "flow_id": "flow-1", "status": "ready", "created_at": "2026-12-01T00:00:00Z", "environment": {"system_id": SYSTEM_ID, "key": "staging"}});
    sql(&state, &format!("INSERT INTO runs (id, flow_id, data, created_at) VALUES ('run-open', 'flow-1', '{run}', '2026-12-01')"));
    let rule = |system_id: &str| format!("INSERT INTO system_rules (system_id, rule_kind, area_kind, detail, created_at) VALUES ('{system_id}', 'evidence_rule', 'email', 'd', 'now')");
    sql(&state, &rule(SYSTEM_ID));
    let same_rule = rule(OTHER_SYSTEM_ID);
    let causes = [
        ("run run-open is not finished", "UPDATE runs SET deleted_at = 'now' WHERE id = 'run-open'"),
        ("a flow named 'Checkout' (flow-same)", "UPDATE flows SET data = jsonb_set(data::jsonb, '{name}', '\"  CHECKOUT \"')::text WHERE id = 'flow-same'"),
        // The same name in another case still conflicts.
        ("a flow named 'Checkout' (flow-same)", "DELETE FROM flows WHERE id = 'flow-same'"),
        ("the evidence rule 'email'", same_rule.as_str()),
    ];
    for (cause, fix) in causes {
        let refused = move_to(&state, "allowed", OTHER_SYSTEM_ID).await;
        assert!(refused.contains(cause), "{refused}");
        assert_eq!(owner(&state), SYSTEM_ID);
        sql(&state, fix);
    }
    assert_eq!(move_to(&state, "allowed", OTHER_SYSTEM_ID).await, "moved");
    // A request that read the Flow before the move cannot save it.
    let outdated = stored_flow(&state);
    let late = state.with_db(|db| save_update(db, SYSTEM_ID, &outdated));
    assert!(matches!(late, Err(ApiError::Conflict(_))));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_that_starts_during_a_move_does_not_keep_the_old_environment() {
    let (state, _base) = fixture().await;
    seed_flow(&state, "flow-1", SYSTEM_ID);
    let flow = stored_flow(&state);
    let url = state.settings.database_url.clone();
    let (locked, wait) = mpsc::channel();
    let mover = thread::spawn(move || {
        let mut other = postgres::Client::connect(&url, postgres::NoTls).unwrap();
        other
            .batch_execute("BEGIN; SELECT 1 FROM flows WHERE id = 'flow-1' FOR UPDATE")
            .unwrap();
        locked.send(()).unwrap();
        thread::sleep(Duration::from_millis(300));
        let moved = format!("UPDATE flows SET data = jsonb_set(data::jsonb, '{{system_id}}', '\"{OTHER_SYSTEM_ID}\"')::text WHERE id = 'flow-1'; COMMIT");
        other.batch_execute(&moved).unwrap();
    });
    wait.recv().unwrap();
    let options = CreateRunOptions {
        environment: Some(EnvironmentRef::parse(SYSTEM_ID, "staging").expect("environment")),
        github: None,
    };
    let refused = create_stored_run_for_flow(&state, &flow, options).await;
    mover.join().unwrap();
    assert!(matches!(refused, Err(ApiError::Conflict(_))));
    let runs: i64 = state
        .with_db(|db| Ok(db.query_one("SELECT COUNT(*) FROM runs WHERE flow_id = 'flow-1'", &[])?.get(0)))
        .expect("count");
    assert_eq!(runs, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_blocked_run_is_finished_and_does_not_stop_a_move() {
    let (state, _base) = fixture().await;
    seed_flow(&state, "flow-1", SYSTEM_ID);
    let run = json!({"id": "run-blocked", "flow_id": "flow-1", "status": "blocked", "created_at": "2026-12-01T00:00:00Z", "environment": {"system_id": SYSTEM_ID, "key": "staging"}});
    sql(&state, &format!("INSERT INTO runs (id, flow_id, data, created_at) VALUES ('run-blocked', 'flow-1', '{run}', '2026-12-01')"));
    assert_eq!(move_to(&state, "allowed", OTHER_SYSTEM_ID).await, "moved");
    assert_eq!(owner(&state), OTHER_SYSTEM_ID);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_update_request_moves_the_flow_and_refuses_a_report_of_another_system() {
    let (state, base) = fixture().await;
    seed_flow(&state, "flow-1", SYSTEM_ID);
    let put = |body: Value| {
        let request = reqwest::Client::new().put(format!("{base}/flows/flow-1"));
        request.bearer_auth("allowed").json(&body).send()
    };
    let report = json!({"id": "report-1", "system_id": SYSTEM_ID, "name": "Speed", "description": null, "template": {}, "created_at": "now", "updated_at": "now"});
    sql(&state, &format!("INSERT INTO reports (id, system_id, data, created_at, updated_at) VALUES ('report-1', '{SYSTEM_ID}', '{report}', 'now', 'now')"));
    let linked = put(json!({"report_ids": ["report-1"]})).await.unwrap();
    assert_eq!(linked.status().as_u16(), 200);
    let refused = put(json!({"system_id": OTHER_SYSTEM_ID})).await.unwrap();
    assert_eq!(refused.status().as_u16(), 400);
    assert_eq!(owner(&state), SYSTEM_ID);
    let without = json!({"system_id": OTHER_SYSTEM_ID, "report_ids": []});
    let moved = put(without).await.unwrap();
    assert_eq!(moved.status().as_u16(), 200);
    let body: Value = moved.json().await.unwrap();
    assert_eq!(body["id"], "flow-1");
    assert_eq!(body["system_id"], OTHER_SYSTEM_ID);
}
