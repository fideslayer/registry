#[tokio::test(flavor = "multi_thread")]
async fn signed_mcp_report_create_records_and_returns_mcp_origin() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-2", "workspace-main", true)).await;
    let state = state_for(auth_address, "origin-mcp-report");
    let system = create_system(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-2", "workspace-main", now(), "o1"),
        Json(CreateSystemRequest {
            name: "Origins".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("system")
    .0;

    let created = create_report(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_v2_headers(
            GATEWAY_SECRET,
            "gw-user-2",
            "workspace-main",
            now(),
            "o2",
            ("mcp", "mcp_oauth", "client-1"),
        ),
        Json(CreateReportRequest {
            system_id: system.id.clone(),
            name: "Origin report".to_string(),
            description: None,
            template: serde_json::json!({"questions": []}),
        }),
    )
    .await
    .expect("report")
    .0;

    assert_eq!(created.origin.channel, "mcp");
    assert_eq!(created.origin.credential_type, "mcp_oauth");
    assert_eq!(created.origin.client, "client-1");
    assert_eq!(created.origin.actor, "unverified");
    let stored = state
        .with_db(|db| {
            crate::modules::api::action_origin_store::load_origin(
                db,
                crate::modules::api::action_origin::RecordType::Report,
                &created.report.id,
            )
        })
        .expect("stored origin");
    assert_eq!(stored, Some(created.origin));
    server.abort();
    drop_state(state);
}
