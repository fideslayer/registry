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
            crate::modules::api::action_origin_read::load_origin(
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

#[tokio::test(flavor = "multi_thread")]
async fn signed_mcp_report_stores_names_sent_in_the_gateway_headers() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-3", "workspace-main", true)).await;
    let state = state_for(auth_address, "origin-mcp-names");
    let system = create_system(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-3", "workspace-main", now(), "n1"),
        Json(CreateSystemRequest {
            name: "Origin names".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("system")
    .0;

    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-3",
        "workspace-main",
        now(),
        "n2",
        &[
            ("x-fideslayer-context-channel", "mcp"),
            ("x-fideslayer-context-credential-type", "mcp_oauth"),
            ("x-fideslayer-context-client", "client-1"),
            ("x-fideslayer-context-name", "Dana%20K.%E2%80%8B"),
            ("x-fideslayer-context-client-name", "FidesLayer"),
        ],
    );
    let created = create_report(
        axum::extract::State(Arc::clone(&state)),
        headers,
        Json(CreateReportRequest {
            system_id: system.id.clone(),
            name: "Names report".to_string(),
            description: None,
            template: serde_json::json!({"questions": []}),
        }),
    )
    .await
    .expect("report")
    .0;

    let actor = state
        .with_db(|db| {
            crate::modules::api::action_origin_actor_read::load_record_actor(
                db,
                crate::modules::api::action_origin::RecordType::Report,
                &created.report.id,
            )
        })
        .expect("stored actor")
        .expect("actor row");
    assert_eq!(actor.subject_name.as_deref(), Some("Dana K."));
    assert_eq!(
        actor.display_name.as_deref(),
        Some("Third-party MCP client")
    );
    server.abort();
    drop_state(state);
}
