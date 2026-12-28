use super::*;

/// Builds an `AppState` on an isolated test database (needs `TEST_DATABASE_URL`).
fn state_for(name: &str) -> AppState {
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir()
            .join(format!("run-soft-delete-{name}-{}", std::process::id())),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: "http://127.0.0.1:1".to_string(),
            auth_service_api_key: "unused".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    AppState::new(settings).expect("state")
}

fn seed(state: &AppState, run: Run) {
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                &[
                    &"flow-1",
                    &concat!(
                        r#"{"id":"flow-1","#,
                        r#""name":"Flow","created_at":"2026-08-10T00:00:00Z"}"#
                    ),
                    &"2026-08-10T00:00:00Z",
                ],
            )?;
            save_run(
                db,
                &StoredRun {
                    run,
                    manager_current: None,
                    manager_last_result: None,
                    manager_langsmith: None,
                    trace_id: None,
                    traceparent: None,
                    harness_job_id: None,
                    child_results: None,
                },
            )
        })
        .expect("seed run");
}

/// Reads the stored Run, including a soft-deleted one.
/// Returns its review note and whether it is soft-deleted.
fn stored_state(state: &AppState, run_id: &str) -> (Option<String>, bool) {
    state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT data::text, deleted_at IS NOT NULL FROM runs WHERE id = $1",
                &[&run_id],
            )?;
            let run: Run = serde_json::from_str::<StoredRun>(&row.get::<_, String>(0))
                .map_err(|err| ApiError::BadRequest(err.to_string()))?
                .run;
            Ok((run.review_note, row.get::<_, bool>(1)))
        })
        .expect("reload run")
}

#[test]
fn soft_delete_refuses_a_running_run_and_keeps_it() {
    let state = state_for("running");
    let run = run_for_test();
    let run_id = run.id.clone();
    seed(&state, run);

    let err = state
        .with_db(|db| soft_delete_run_locked(db, &run_id, "flow-1"))
        .expect_err("running run must not be deleted");
    assert!(matches!(err, ApiError::BadRequest(_)));
    assert!(!stored_state(&state, &run_id).1);
}

#[test]
fn soft_delete_sets_deleted_at_for_a_finished_run() {
    let state = state_for("done");
    let run = Run {
        status: RunStatus::Done,
        ..run_for_test()
    };
    let run_id = run.id.clone();
    seed(&state, run);

    let deleted = state
        .with_db(|db| soft_delete_run_locked(db, &run_id, "flow-1"))
        .expect("soft delete");
    assert!(deleted.deleted_at.is_some());
    assert!(stored_state(&state, &run_id).1);
}

#[test]
fn locked_write_refuses_a_run_that_is_not_in_the_authorized_flow() {
    let state = state_for("flow-mismatch");
    let run = Run {
        status: RunStatus::Done,
        ..run_for_test()
    };
    let run_id = run.id.clone();
    seed(&state, run);

    let err = state
        .with_db(|db| soft_delete_run_locked(db, &run_id, "flow-other"))
        .expect_err("flow mismatch must be refused");
    assert!(matches!(err, ApiError::NotFound));
    assert!(!stored_state(&state, &run_id).1);

    let err = state
        .with_db(|db| {
            update_run_locked(
                db,
                &run_id,
                "flow-other",
                UpdateRunRequest {
                    review_decision: None,
                    review_note: Some("x".to_string()),
                },
                crate::modules::api::service::ReviewerKind::Agent,
            )
        })
        .expect_err("flow mismatch must be refused");
    assert!(matches!(err, ApiError::NotFound));
    assert_eq!(stored_state(&state, &run_id).0, None);
}

#[test]
fn soft_delete_waits_for_a_row_lock_held_by_another_writer() {
    let state = state_for("row-lock-wait");
    let run = Run {
        status: RunStatus::Done,
        ..run_for_test()
    };
    let run_id = run.id.clone();
    seed(&state, run);

    // A second connection holds the row lock, as another writer would.
    let mut holder = postgres::Client::connect(&state.settings.database_url, postgres::NoTls)
        .expect("second connection");
    holder.batch_execute("BEGIN").expect("begin");
    holder
        .query("SELECT 1 FROM runs WHERE id = $1 FOR UPDATE", &[&run_id])
        .expect("hold row lock");
    std::thread::scope(|scope| {
        let waiter =
            scope.spawn(|| state.with_db(|db| soft_delete_run_locked(db, &run_id, "flow-1")));
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            !waiter.is_finished(),
            "soft delete must wait for the row lock"
        );
        holder.batch_execute("COMMIT").expect("release row lock");
        waiter
            .join()
            .expect("waiter thread")
            .expect("soft delete after release");
    });
    assert!(stored_state(&state, &run_id).1);
}
