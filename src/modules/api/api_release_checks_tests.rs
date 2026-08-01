use super::*;

#[test]
fn release_check_status_projects_run_set_for_human_review() {
    let mut passed = stored_run_for_test();
    passed.run.id = "run-pass".to_string();
    passed.run.status = RunStatus::Done;
    passed.run.review_decision = Some(ReviewDecision::Pass);
    let mut blocked = stored_run_for_test();
    blocked.run.id = "run-blocked".to_string();
    blocked.run.status = RunStatus::Blocked;
    blocked.run.blocked_bucket = Some("product_bug".to_string());
    let check = ReleaseCheck {
        id: "check-1".to_string(),
        change_context: serde_json::json!({ "kind": "manual", "summary": "Checkout release" }),
        environment_key: "staging".to_string(),
        flow_ids: vec!["flow-pass".to_string(), "flow-blocked".to_string()],
        run_ids: vec!["run-pass".to_string(), "run-blocked".to_string()],
        status: ReleaseCheckStatus::Running,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let status = release_check_status(&check, &[passed, blocked]);

    assert_eq!(status, ReleaseCheckStatus::Blocked);
}

#[test]
fn release_check_round_trips_through_storage() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    init_db_for_test(&db).unwrap();
    let check = ReleaseCheck {
        id: "check-1".to_string(),
        change_context: serde_json::json!({ "kind": "pull_request", "number": 108 }),
        environment_key: "qa".to_string(),
        flow_ids: vec!["flow-1".to_string(), "flow-2".to_string()],
        run_ids: vec!["run-1".to_string(), "run-2".to_string()],
        status: ReleaseCheckStatus::Running,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    save_release_check_for_test(&db, &check).unwrap();
    let loaded = load_release_checks_for_test(&db).unwrap();

    assert_eq!(loaded, vec![check]);
}

#[test]
fn create_release_check_request_accepts_attached_run_ids() {
    let request: CreateReleaseCheckRequest = serde_json::from_value(serde_json::json!({
        "change_context": { "summary": "Checkout report" },
        "environment_key": "staging",
        "flow_ids": ["flow-1", "flow-2"],
        "run_ids": ["run-1", "run-2"]
    }))
    .unwrap();

    assert_eq!(request.run_ids, vec!["run-1", "run-2"]);
}
