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
