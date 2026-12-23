use super::system_delete_test_support::{fixture, SYSTEM_ID};
use super::*;
use crate::modules::api::service::run_check_progress;

#[tokio::test(flavor = "multi_thread")]
async fn run_progress_reads_planning_then_running_then_none() {
    let (state, _base) = fixture().await;
    let data = serde_json::json!({"id": "progress-flow", "system_id": SYSTEM_ID, "name": "Checkout", "instructions": "Verify checkout", "created_at": "2026-12-01T00:00:00Z"});
    let flow: Flow = serde_json::from_value(data).expect("flow");
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");
    let stored = create_stored_run_for_flow(
        &state,
        &flow,
        CreateRunOptions {
            environment: None,
            github: None,
        },
    )
    .await
    .expect("run");
    let run_id = stored.run.id;
    let progress = |state: &AppState| {
        state
            .with_db(|db| run_check_progress(db, &run_id))
            .expect("progress")
    };
    assert_eq!(progress(&state), Some("planning"));
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO run_plans (run_id, plan, updated_at) VALUES ($1, '{}', 'now')",
                &[&run_id],
            )?;
            Ok(())
        })
        .expect("plan saved");
    assert_eq!(progress(&state), Some("running"));
    state
        .with_db(|db| {
            let mut finished = load_run(db, &run_id)?.expect("stored run");
            finished.run.steps = Some(Vec::new());
            save_run(db, &finished)
        })
        .expect("run finished");
    assert_eq!(progress(&state), None);
}
