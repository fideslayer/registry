#[tokio::test(flavor = "multi_thread")]
async fn signed_browser_session_report_create_records_ui_origin() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-2", "workspace-main", true)).await;
    let state = state_for(auth_address, "origin-ui-report");
    let system = create_system(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-2", "workspace-main", now(), "o4"),
        Json(CreateSystemRequest {
            name: "Origins UI".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("system")
    .0;

    let created = create_report(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-2", "workspace-main", now(), "o5"),
        Json(CreateReportRequest {
            system_id: system.id.clone(),
            name: "UI report".to_string(),
            description: None,
            template: serde_json::json!({"questions": []}),
        }),
    )
    .await
    .expect("report")
    .0;

    assert_eq!(created.origin.channel, "ui");
    assert_eq!(created.origin.credential_type, "session");
    assert_eq!(created.origin.client, "-");
    server.abort();
    drop_state(state);
}
