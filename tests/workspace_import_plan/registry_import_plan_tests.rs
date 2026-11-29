include!("registry_import_plan_denial.rs");
include!("registry_import_plan_reimport.rs");

#[test]
#[expect(
    clippy::tests_outside_test_module,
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

        assert_denied_import_plan_is_idempotent(
            &client, &api_url, &database_url, baseline_systems, baseline_flows, baseline_environments,
        )
        .await;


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

        assert_reimport_and_update(&client, &api_url, &database_url, baseline_flows).await;
        let blocked_document = json!({
            "version": "2.0.0",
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
