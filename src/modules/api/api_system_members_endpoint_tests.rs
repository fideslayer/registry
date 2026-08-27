use super::*;

include!("api_system_members_mock_auth.rs");

#[tokio::test(flavor = "multi_thread")]
async fn system_members_api_requires_owner_for_member_management() {
    use axum::{routing::post, Router};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("mock Auth Service listener");
    let address = listener.local_addr().expect("mock Auth Service address");
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/v1/verify", post(mock_member_auth_verify)))
            .await
            .expect("mock Auth Service serves");
    });
    let root = member_test_root();
    let state = std::sync::Arc::new(tokio::task::block_in_place(|| {
        AppState::new(member_test_settings(root.join("artifacts"), format!("http://{address}")))
        .expect("app state created")
    }));
    state
        .with_db(|db| {
            let system_id = uuid::Uuid::parse_str(SYSTEM_ID).expect("system UUID");
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
                &[
                    &system_id,
                    &"Marketing",
                    &"workspace-main",
                    &"2026-01-01T00:00:00Z",
                ],
            )?;
            Ok(())
        })
        .expect("system seeded");
    let no_headers = axum::http::HeaderMap::new();
    let unauthorized = list_system_members(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path("marketing".to_string()),
        no_headers,
    )
    .await
    .expect_err("missing principal denied");
    assert!(matches!(unauthorized, ApiError::Unauthorized));

    let owner_headers = auth_test_support::auth_headers("owner-token");
    let owner = upsert_system_member(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path((SYSTEM_ID.to_string(), "ofek".to_string())),
        owner_headers.clone(),
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Owner,
        }),
    )
    .await
    .expect("first owner bootstrapped")
    .0;
    assert_eq!(owner.role, SystemMemberRole::Owner);

    let viewer = upsert_system_member(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path((SYSTEM_ID.to_string(), "stakeholder".to_string())),
        owner_headers,
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Viewer,
        }),
    )
    .await
    .expect("owner adds viewer")
    .0;
    assert_eq!(viewer.role, SystemMemberRole::Viewer);

    let mut viewer_headers = auth_test_support::auth_headers("viewer-token");
    viewer_headers.insert(
        "x-fideslayer-user-id",
        "ofek".parse().expect("spoofed header value"),
    );
    let forbidden = upsert_system_member(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path((SYSTEM_ID.to_string(), "qa".to_string())),
        viewer_headers,
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Manager,
        }),
    )
    .await
    .expect_err("viewer cannot manage access");
    assert!(matches!(forbidden, ApiError::Forbidden));
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
    std::fs::remove_dir_all(root).expect("test root removed");
}
