use super::system_delete_assertions::*;
use super::system_delete_test_support::*;
use super::*;
use reqwest::{Method, StatusCode};

#[tokio::test(flavor = "multi_thread")]
async fn system_delete_denies_active_children_and_mcp_reads_without_destroying_history() {
    let (state, base) = fixture().await;
    seed_relations(&state);
    let report_id = create_report_fixture(&base).await;
    let audit = report_audit(&state, &report_id);
    let flow = flow_for_test();
    state
        .with_db(|db| {
            save_flow_for_test(db, &flow)?;
            save_run_for_test(db, &stored_run_for_test())?;
            let environments = load_environment_settings_for_test(db, "default")?;
            save_environment_settings_for_test(db, "default", &environments)?;
            Ok(())
        })
        .unwrap();
    let principal = GatewayPrincipal {
        user_id: "viewer".to_string(),
        workspace_id: "workspace-main".to_string(),
        channel: "ui",
        credential_type: "session",
        client: "-".to_string(),
        actor: "unverified",
        subject_name: None,
        client_name: None,
    };
    let args = serde_json::json!({"flow_id": flow.id});
    assert!(mcp_read_tool(&state, "get_flow", &args, Some(&principal)).is_ok());
    assert_status(
        Method::DELETE,
        &format!("{base}/systems/{SYSTEM_ID}"),
        "allowed",
        StatusCode::NO_CONTENT,
    )
    .await;
    assert_eq!(report_audit(&state, &report_id), audit);
    for path in [format!("reports/{report_id}"), format!("flows/{}", flow.id)] {
        assert_status(
            Method::GET,
            &format!("{base}/{path}"),
            "allowed",
            StatusCode::FORBIDDEN,
        )
        .await;
    }
    for path in ["reports", "flows"] {
        let rows: Value = request(Method::GET, &format!("{base}/{path}"), "allowed")
            .await
            .json()
            .await
            .unwrap();
        assert_eq!(rows, serde_json::json!([]));
    }
    for (name, arguments) in [
        ("get_flow", args),
        ("get_run_status", serde_json::json!({"run_id": "run-1"})),
    ] {
        assert!(mcp_read_tool(&state, name, &arguments, Some(&principal)).is_err());
    }
    assert!(
        state
            .with_db(|db| load_environment_settings_for_test(db, "default"))
            .unwrap()
            .environments
            .is_empty(),
        "legacy compatibility JSON must not resurrect the deleted environment"
    );
    state
        .with_db(|db| {
            assert!(
                load_flows_for_test(db)?
                    .iter()
                    .any(|stored| stored.id == flow.id)
            );
            assert_eq!(
                db.query_one("SELECT count(*) FROM runs", &[])?
                    .get::<_, i64>(0),
                1
            );
            assert_eq!(
                db.query_one("SELECT count(*) FROM system_members", &[])?
                    .get::<_, i64>(0),
                1
            );
            Ok(())
        })
        .unwrap();
}
