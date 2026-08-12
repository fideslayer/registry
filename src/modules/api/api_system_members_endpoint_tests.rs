use super::*;

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::too_many_lines,
    reason = "the endpoint test documents the full local-membership authorization flow"
)]
async fn system_members_api_requires_owner_for_member_management() {
    use axum::{
        http::{header, HeaderMap, StatusCode},
        routing::post,
        Json, Router,
    };

    async fn verify(headers: HeaderMap) -> Result<Json<serde_json::Value>, StatusCode> {
        if headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok())
            != Some("registry-secret")
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        let user_id = match headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
        {
            Some("Bearer owner-token") => "ofek",
            Some("Bearer viewer-token") => "stakeholder",
            _ => return Err(StatusCode::UNAUTHORIZED),
        };
        Ok(Json(serde_json::json!({
            "user_id": user_id,
            "auth0_sub": format!("auth0|{user_id}"),
            "email": null,
            "email_verified": false,
            "workspace_ids": ["workspace-main"]
        })))
    }

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("mock Auth Service listener");
    let address = listener.local_addr().expect("mock Auth Service address");
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/v1/verify", post(verify)))
            .await
            .expect("mock Auth Service serves");
    });
    let auth_service_url = format!("http://{address}");
    let root =
        std::env::temp_dir().join(format!("fideslayer-system-members-{}", std::process::id()));
    let state = std::sync::Arc::new(tokio::task::block_in_place(|| {
        AppState::new(member_test_settings(
            root.join("artifacts"),
            auth_service_url,
        ))
        .expect("app state created")
    }));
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
        axum::extract::Path(("marketing".to_string(), "ofek".to_string())),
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
        axum::extract::Path(("marketing".to_string(), "stakeholder".to_string())),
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
        axum::extract::Path(("marketing".to_string(), "qa".to_string())),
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
