#[tokio::test(flavor = "multi_thread")]
async fn signed_rest_rejects_missing_wrong_key_and_malformed_bearer_without_downgrade() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "auth-modes");
    for (name, value) in [
        ("x-mcp-api-key", None),
        ("x-mcp-api-key", Some("wrong")),
        ("authorization", Some("Basic invalid")),
        ("authorization", Some("Bearer ")),
    ] {
        let mut headers = signed_gateway_headers(
            GATEWAY_SECRET, "gw-user-1", "workspace-main", now(), "mode-test",
        );
        if let Some(value) = value {
            headers.insert(name, value.parse().unwrap());
        } else {
            headers.remove(name);
        }
        let result = create_system(
            axum::extract::State(Arc::clone(&state)), headers,
            Json(CreateSystemRequest {
                name: "RejectedAuthMode".to_string(),
                workspace_id: "workspace-main".to_string(),
                approval_scope: None,
            }),
        ).await;
        assert!(matches!(result, Err(ApiError::Unauthorized | ApiError::CredentialMissing | ApiError::CredentialScheme)), "{name}: {result:?}");
    }
    let count = state.with_db(|db| Ok(db.query_one(
        "SELECT count(*) FROM systems WHERE name = $1", &[&"RejectedAuthMode"],
    )?.try_get::<_, i64>(0)?)).expect("count rejected rows");
    assert_eq!(count, 0);
    server.abort();
    drop_state(state);
}
