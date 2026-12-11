use super::system_delete_test_support::{fixture, SYSTEM_ID};

const GITHUB_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

type GithubColumns = (Option<String>, Option<String>, Option<i64>, Option<String>);

fn github_flow() -> Flow {
    Flow {
        system_id: Some(SYSTEM_ID.to_string()),
        id: "mcp-github-flow".to_string(),
        name: "Checkout".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    }
}

fn github_args(head_sha: &str) -> Value {
    serde_json::json!({
        "flow_id": "mcp-github-flow",
        "github": {
            "repository_id": "123",
            "repository": "owner/name",
            "pr_number": 7,
            "head_sha": head_sha,
        }
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_stores_valid_github_context() {
    let (state, _base) = fixture().await;
    let flow = github_flow();
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) VALUES ($1, '123', 'owner/name', $2)",
                &[
                    &uuid::Uuid::parse_str(SYSTEM_ID).expect("system id"),
                    &crate::modules::api::clock::now_rfc3339(),
                ],
            )?;
            Ok(())
        })
        .expect("system linked");

    let result = mcp_tool_call(&state, "create_run_for_flow", &github_args(GITHUB_SHA), None)
        .await
        .expect("run created");
    let run_id = result["content"][0]["json"]["run"]["id"]
        .as_str()
        .expect("run id")
        .to_string();
    let columns: GithubColumns = state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT github_repository_id, github_repository, github_pr_number, github_head_sha FROM runs WHERE id = $1",
                &[&run_id],
            )?;
            Ok((row.get(0), row.get(1), row.get(2), row.get(3)))
        })
        .expect("github columns");
    assert_eq!(
        columns,
        (
            Some("123".to_string()),
            Some("owner/name".to_string()),
            Some(7),
            Some(GITHUB_SHA.to_string()),
        )
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_rejects_invalid_github_head_sha() {
    let (state, _base) = fixture().await;
    let flow = github_flow();
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");

    let error = mcp_tool_call(
        &state,
        "create_run_for_flow",
        &github_args(&GITHUB_SHA.to_uppercase()),
        None,
    )
    .await
    .expect_err("uppercase head_sha rejected");
    assert_eq!(error.code, -32099);
    assert!(error.message.contains("head_sha"), "{}", error.message);
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_accepts_null_github_context() {
    let (state, _base) = fixture().await;
    let flow = github_flow();
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");
    let args = serde_json::json!({ "flow_id": "mcp-github-flow", "github": null });

    let result = mcp_tool_call(&state, "create_run_for_flow", &args, None)
        .await
        .expect("run created without github context");
    let run_id = result["content"][0]["json"]["run"]["id"]
        .as_str()
        .expect("run id")
        .to_string();
    let columns: GithubColumns = state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT github_repository_id, github_repository, github_pr_number, github_head_sha FROM runs WHERE id = $1",
                &[&run_id],
            )?;
            Ok((row.get(0), row.get(1), row.get(2), row.get(3)))
        })
        .expect("github columns");
    assert_eq!(columns, (None, None, None, None));
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_rejects_invalid_github_repository_id() {
    let (state, _base) = fixture().await;
    let flow = github_flow();
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");
    let mut args = github_args(GITHUB_SHA);
    args["github"]["repository_id"] = serde_json::json!("0123");

    let error = mcp_tool_call(&state, "create_run_for_flow", &args, None)
        .await
        .expect_err("leading-zero repository_id rejected");
    assert_eq!(error.code, -32099);
    assert!(error.message.contains("repository_id"), "{}", error.message);
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_rejects_invalid_github_pr_number() {
    let (state, _base) = fixture().await;
    let flow = github_flow();
    state
        .with_db(|db| save_flow(db, &flow))
        .expect("flow saved");
    let mut args = github_args(GITHUB_SHA);
    args["github"]["pr_number"] = serde_json::json!(0);

    let error = mcp_tool_call(&state, "create_run_for_flow", &args, None)
        .await
        .expect_err("zero pr_number rejected");
    assert_eq!(error.code, -32602);
    assert!(error.message.contains("pr_number"), "{}", error.message);
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_rejects_repository_not_linked_to_system() {
    let (state, _base) = fixture().await;
    state
        .with_db(|db| save_flow(db, &github_flow()))
        .expect("flow saved");
    let mut args = github_args(GITHUB_SHA);
    args["github"]["repository_id"] = "999".into();

    let result = mcp_tool_call(&state, "create_run_for_flow", &args, None).await;
    assert!(result.is_err(), "run for an unlinked repository must be refused");
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_retry_run_keeps_github_context() {
    let (state, _base) = fixture().await;
    state
        .with_db(|db| save_flow(db, &github_flow()))
        .expect("flow saved");
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) VALUES ($1, '123', 'owner/name', $2)",
                &[
                    &uuid::Uuid::parse_str(SYSTEM_ID).expect("system id"),
                    &crate::modules::api::clock::now_rfc3339(),
                ],
            )?;
            Ok(())
        })
        .expect("system linked");
    let created = mcp_tool_call(&state, "create_run_for_flow", &github_args(GITHUB_SHA), None)
        .await
        .expect("run created");
    let run_id = created["content"][0]["json"]["run"]["id"]
        .as_str()
        .expect("run id")
        .to_string();

    let retried = mcp_tool_call(&state, "retry_run", &serde_json::json!({ "run_id": run_id }), None)
        .await
        .expect("run retried");
    let retry_id = retried["content"][0]["json"]["run"]["id"]
        .as_str()
        .expect("retry run id")
        .to_string();
    let columns: GithubColumns = state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT github_repository_id, github_repository, github_pr_number, github_head_sha FROM runs WHERE id = $1",
                &[&retry_id],
            )?;
            Ok((row.get(0), row.get(1), row.get(2), row.get(3)))
        })
        .expect("github columns");
    assert_eq!(
        columns,
        (
            Some("123".to_string()),
            Some("owner/name".to_string()),
            Some(7),
            Some(GITHUB_SHA.to_string()),
        )
    );
}
