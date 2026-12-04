#[expect(
    clippy::missing_assert_message,
    clippy::needless_borrow,
    reason = "the extracted assertion sequence retains its established integration-test diagnostics"
)]
async fn assert_denied_import_plan_is_idempotent(
    client: &reqwest::Client,
    api_url: &str,
    database_url: &str,
    baseline_systems: i64,
    baseline_flows: i64,
    baseline_environments: i64,
) {
    let unauthorized = client
        .post(format!("{api_url}/workspaces/workspace-main/import/plan"))
        .json(&import_document())
        .send()
        .await
        .expect("unauthorized plan response");
    assert!(!unauthorized.status().is_success());

    let denied_plan = plan(&client, &api_url).await;
    assert_eq!(denied_plan["valid"], true, "{denied_plan}");
    assert_eq!(denied_plan["systems"][0]["action"], "create");
    assert_eq!(denied_plan["flows"][0]["action"], "create");
    assert_eq!(denied_plan["environments"][0]["action"], "create");
    let denied_plan_id = denied_plan["plan_id"].as_str().expect("plan id");
    assert_eq!(count_rows(&database_url, "systems").await, baseline_systems);
    assert_eq!(count_rows(&database_url, "flows").await, baseline_flows);
    assert_eq!(
        count_rows(&database_url, "environments").await,
        baseline_environments
    );

    let denied = decide(&client, &api_url, denied_plan_id, "deny").await;
    assert_eq!(denied.status(), reqwest::StatusCode::OK);
    assert_eq!(
        denied.json::<Value>().await.expect("deny body")["status"],
        "denied"
    );
    let replay = decide(&client, &api_url, denied_plan_id, "approve").await;
    assert_eq!(replay.status(), reqwest::StatusCode::CONFLICT);
    let wrong_workspace = client
        .post(format!(
            "{api_url}/workspaces/workspace-other/import/plans/{denied_plan_id}/decision"
        ))
        .bearer_auth("user-token")
        .json(&json!({"decision": "approve"}))
        .send()
        .await
        .expect("wrong workspace decision response");
    assert_eq!(wrong_workspace.status(), reqwest::StatusCode::NOT_FOUND);

    assert_eq!(count_rows(&database_url, "systems").await, baseline_systems);
}
