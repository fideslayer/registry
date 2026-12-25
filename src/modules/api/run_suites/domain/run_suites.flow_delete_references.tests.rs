use super::super::system_delete_assertions::assert_status;
use super::super::system_delete_test_support::fixture;
use super::*;
use reqwest::{Method, StatusCode};

#[tokio::test(flavor = "multi_thread")]
async fn flow_delete_is_refused_while_a_run_or_run_suite_references_it() {
    let (state, base) = fixture().await;
    let flow = |id: &str| Flow {
        id: id.to_string(),
        ..flow_for_test()
    };
    let suite = RunSuite {
        id: "suite-1".to_string(),
        change_context: serde_json::json!({}),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: vec!["flow-suite".to_string()],
        run_ids: Vec::new(),
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };
    let mut run = stored_run_for_test();
    run.run.flow_id = "flow-run".to_string();
    state
        .with_db(|db| {
            for id in ["flow-run", "flow-suite", "flow-free"] {
                save_flow_for_test(db, &flow(id))?;
            }
            save_run_for_test(db, &run)?;
            save_run_suite(db, &suite)
        })
        .unwrap();
    let url = |id: &str| format!("{base}/flows/{id}");
    for (id, token, status) in [
        ("flow-run", "allowed", StatusCode::BAD_REQUEST),
        ("flow-suite", "allowed", StatusCode::BAD_REQUEST),
        ("flow-free", "allowed", StatusCode::NO_CONTENT),
        ("flow-free", "allowed", StatusCode::NOT_FOUND),
        ("flow-run", "denied", StatusCode::FORBIDDEN),
    ] {
        assert_status(Method::DELETE, &url(id), token, status).await;
    }
}
