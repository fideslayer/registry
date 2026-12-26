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
    let mut args = github_args(GITHUB_SHA);
    args["github"]["pr_title"] = serde_json::json!("feat: x");
    let created = mcp_tool_call(&state, "create_run_for_flow", &args, None)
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
    let title: Option<String> = state
        .with_db(|db| Ok(db.query_one("SELECT github_pr_title FROM runs WHERE id = $1", &[&retry_id])?.get(0)))
        .expect("title");
    assert_eq!(title.as_deref(), Some("feat: x"));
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
async fn mcp_retry_run_refuses_partial_github_context() {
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
    state
        .with_db(|db| {
            db.execute("UPDATE runs SET github_head_sha = NULL WHERE id = $1", &[&run_id])?;
            Ok(())
        })
        .expect("head sha cleared");

    let error = mcp_tool_call(&state, "retry_run", &serde_json::json!({ "run_id": run_id }), None)
        .await
        .expect_err("a partial GitHub context must stop the retry");
    assert_eq!(error.code, -32099);
    assert!(error.message.contains("incomplete"), "{}", error.message);
}
