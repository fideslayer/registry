// Write path via require_workspace_membership: POST /api/v1/systems

#[tokio::test(flavor = "multi_thread")]
async fn create_system_persists_for_authorized_signed_gateway_identity() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-2", "workspace-main", true)).await;
    let state = state_for(auth_address, "create-system-green");

    let created = create_system(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-2", "workspace-main", now(), "n7"),
        Json(CreateSystemRequest {
            name: "Billing".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("authorized creation")
    .0;

    let system_id = uuid::Uuid::parse_str(&created.id).expect("generated system UUID");
    assert_eq!(
        state
            .with_db(|db| Ok(db
                .query_one("SELECT name FROM systems WHERE id = $1", &[&system_id])?
                .try_get::<_, String>(0)?))
            .expect("stored system name"),
        "Billing"
    );
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn create_system_rejects_tampered_signature_and_persists_nothing() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-2", "workspace-main", true)).await;
    let state = state_for(auth_address, "create-system-tampered");

    let mut headers =
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-2", "workspace-main", now(), "n8");
    headers.insert(
        "x-fideslayer-context-signature",
        "0".repeat(68).parse().unwrap(),
    );

    let result = create_system(
        axum::extract::State(Arc::clone(&state)),
        headers,
        Json(CreateSystemRequest {
            name: "ShouldNotPersist".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await;

    assert!(matches!(result, Err(ApiError::Unauthorized)), "{result:?}");
    let count = state
        .with_db(|db| {
            Ok(db
                .query_one(
                    "SELECT count(*) FROM systems WHERE name = $1",
                    &[&"ShouldNotPersist"],
                )?
                .try_get::<_, i64>(0)?)
        })
        .expect("count query");
    assert_eq!(count, 0, "rejected write must leave no persisted row");
    server.abort();
    drop_state(state);
}
