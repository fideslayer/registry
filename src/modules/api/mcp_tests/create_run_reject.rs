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
    assert_eq!(error.code, -32602);
    assert!(error.message.contains("head_sha"), "{}", error.message);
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
    assert_eq!(error.code, -32602);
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

    let error = mcp_tool_call(&state, "create_run_for_flow", &args, None)
        .await
        .expect_err("run for an unlinked repository must be refused");
    assert_eq!(error.code, -32602);
    assert!(error.message.contains("not linked"), "{}", error.message);
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_create_run_rejects_repository_name_not_matching_link() {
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
    args["github"]["repository"] = "owner/other".into();

    let error = mcp_tool_call(&state, "create_run_for_flow", &args, None)
        .await
        .expect_err("a name that differs from the linked repository must be refused");
    assert_eq!(error.code, -32602);
    assert!(error.message.contains("does not match"), "{}", error.message);
}
