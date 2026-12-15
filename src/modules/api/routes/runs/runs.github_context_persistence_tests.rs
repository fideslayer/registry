use super::system_delete_test_support::{fixture, SYSTEM_ID};
use super::*;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

type GithubColumns = (Option<String>, Option<String>, Option<i64>, Option<String>);

/// Reads the four GitHub context columns of one Run row.
fn github_columns(state: &AppState, run_id: &str) -> GithubColumns {
    state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT github_repository_id, github_repository, github_pr_number, github_head_sha FROM runs WHERE id = $1",
                &[&run_id],
            )?;
            Ok((row.get(0), row.get(1), row.get(2), row.get(3)))
        })
        .expect("github columns")
}

#[tokio::test(flavor = "multi_thread")]
async fn run_persists_github_context_columns_only_when_given() {
    let (state, _base) = fixture().await;
    let flow = Flow {
        system_id: Some(SYSTEM_ID.to_string()),
        id: "github-flow".to_string(),
        name: "Checkout".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    };
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");
    let github = RunGithubContext {
        repository_id: "123".to_string(),
        repository: "owner/name".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
        pr_title: None,
    };

    let with_github = create_stored_run_for_flow(
        &state,
        &flow,
        CreateRunOptions {
            environment: None,
            github: Some(github),
        },
    )
    .await
    .expect("run with github");
    let without_github = create_stored_run_for_flow(
        &state,
        &flow,
        CreateRunOptions {
            environment: None,
            github: None,
        },
    )
    .await
    .expect("run without github");

    assert_eq!(
        github_columns(&state, &with_github.run.id),
        (
            Some("123".to_string()),
            Some("owner/name".to_string()),
            Some(7),
            Some(SHA.to_string()),
        )
    );
    assert_eq!(
        github_columns(&state, &without_github.run.id),
        (None, None, None, None)
    );
}
