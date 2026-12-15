use super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use super::OLD;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn verdict_names_the_pull_request_of_the_run() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let run = RunSeed {
        id: "run-1",
        flow_id: "flow-checkout",
        repository_id: "123",
        created_at: OLD,
        status: "done",
        review: Some("pass"),
    };
    seed_run(&state, &run);
    state
        .with_db(|db| {
            db.execute(
                "UPDATE runs SET github_pr_title = 'feat: x' WHERE id = 'run-1'",
                &[],
            )?;
            Ok(())
        })
        .expect("title");
    let (_, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(
        body["pull_request"],
        json!({"repository": "owner/name", "number": 7, "title": "feat: x", "head_sha": SHA, "url": "https://github.com/owner/name/pull/7"})
    );
}
