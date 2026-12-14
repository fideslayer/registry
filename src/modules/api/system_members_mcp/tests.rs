use super::*;
include!("../api_system_members_mock_auth_support.rs");

#[tokio::test(flavor = "multi_thread")]
async fn mcp_owner_upserts_lists_and_removes_members() {
    let (auth_service_url, server) = start_member_auth_service().await;
    let root = member_test_root();
    let state = std::sync::Arc::new(tokio::task::block_in_place(|| {
        AppState::new(member_test_settings(
            root.join("artifacts"),
            auth_service_url,
        ))
        .expect("app state created")
    }));
    state
        .with_db(|db| {
            seed_system(db, SYSTEM_ID, "Marketing");
            Ok(())
        })
        .expect("system seeded");
    let headers = auth_test_support::auth_headers("owner-token");
    let tool = |name: &'static str, args: serde_json::Value| {
        let st = &state;
        let hd = &headers;
        async move {
            crate::modules::api::service::mcp_tools_systems::systems_tool_call(st, hd, name, &args)
                .await
                .expect("system member tool")
        }
    };
    tool(
        "upsert_system_member",
        serde_json::json!({ "system_id": SYSTEM_ID, "user_id": "ofek", "role": "owner" }),
    )
    .await
    .expect("owner bootstrapped");
    tool(
        "upsert_system_member",
        serde_json::json!({ "system_id": SYSTEM_ID, "user_id": "stakeholder", "role": "viewer" }),
    )
    .await
    .expect("viewer added");
    let listed = tool(
        "list_system_members",
        serde_json::json!({ "system_id": SYSTEM_ID }),
    )
    .await
    .expect("members listed");
    assert_eq!(
        listed["content"][0]["json"]["members"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );

    let removed = tool(
        "remove_system_member",
        serde_json::json!({ "system_id": SYSTEM_ID, "user_id": "stakeholder" }),
    )
    .await
    .expect("viewer removed");
    assert_eq!(
        removed["content"][0]["json"]["members"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );

    let anonymous = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        &state,
        &axum::http::HeaderMap::new(),
        "list_system_members",
        &serde_json::json!({ "system_id": SYSTEM_ID }),
    )
    .await
    .expect("system member tool");
    assert!(
        anonymous.is_err(),
        "members without a bearer token fail closed"
    );
    server.abort();
}
