#[test]
#[expect(
    clippy::tests_outside_test_module,
    clippy::too_many_lines,
    reason = "integration test targets are compiled only by Cargo's test harness"
)]
fn registry_plans_then_applies_or_denies_the_import() {
    let (admin_url, database_url) = create_database();
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    runtime.block_on(async {
        let (auth_url, auth_task) = spawn_auth_service().await;
        let (api_url, registry_task) = spawn_registry(&database_url, &auth_url).await;
        let client = reqwest::Client::new();
        let baseline_systems = count_rows(&database_url, "systems").await;
        let baseline_flows = count_rows(&database_url, "flows").await;
        let baseline_environments = count_rows(&database_url, "environments").await;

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

        let approved_plan = plan(&client, &api_url).await;
        let approved_plan_id = approved_plan["plan_id"].as_str().expect("plan id");
        let approved = decide(&client, &api_url, approved_plan_id, "approve").await;
        let approved_status = approved.status();
        let approved_body = approved.text().await.expect("approve body");
        assert_eq!(approved_status, reqwest::StatusCode::OK, "{approved_body}");
        assert_eq!(
            serde_json::from_str::<Value>(&approved_body).expect("approve json")["status"],
            "applied"
        );

        assert_eq!(
            count_rows(&database_url, "systems").await,
            baseline_systems + 1
        );
        assert_eq!(count_rows(&database_url, "flows").await, baseline_flows + 1);
        assert_eq!(
            count_rows(&database_url, "environments").await,
            baseline_environments + 1
        );

        let blocked_document = json!({
            "version": 2,
            "systems": [{
                "name": "Back office",
                "flows": [],
                "environments": {"import-preview": {"prompt": "Take ownership"}}
            }]
        });
        let blocked_plan = plan_document(&client, &api_url, &blocked_document).await;
        assert_eq!(blocked_plan["valid"], false, "{blocked_plan}");
        assert_eq!(blocked_plan["environments"][0]["action"], "conflict");
        assert_eq!(
            blocked_plan["blockers"][0]["code"],
            "environment_ownership_conflict"
        );
        let blocked_approval = decide(
            &client,
            &api_url,
            blocked_plan["plan_id"].as_str().expect("blocked plan id"),
            "approve",
        )
        .await;
        assert_eq!(blocked_approval.status(), reqwest::StatusCode::CONFLICT);

        let stale_plan = plan(&client, &api_url).await;
        update_environment_prompt(&database_url, "Changed after planning").await;
        let stale = decide(
            &client,
            &api_url,
            stale_plan["plan_id"].as_str().expect("stale plan id"),
            "approve",
        )
        .await;
        assert_eq!(stale.status(), reqwest::StatusCode::CONFLICT);

        registry_task.abort();
        auth_task.abort();
        drop(registry_task.await);
        drop(auth_task.await);
    });
    drop(runtime);
    drop_database(&admin_url, &database_url);
}
