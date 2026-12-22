use super::*;
include!("api_token_attribute_profile_test_settings.rs");
#[path = "test_harness/database_reconnect.rs"]
mod database_reconnect_tests;

#[tokio::test(flavor = "multi_thread")]
async fn token_attribute_profile_proxies_only_the_callers_bearer_token() {
    use axum::{
        http::{HeaderMap, StatusCode},
        routing::get,
        Json, Router,
    };
    use std::sync::{Arc, Mutex};

    let captured = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&captured);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    let auth_server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new()
                .route(
                    "/v1/verify",
                    axum::routing::post(|| async { Json(serde_json::json!({})) }),
                )
                .route(
                    "/v1/me/custom-agent/capabilities",
                    get(move |headers: HeaderMap| {
                        let recorded = Arc::clone(&recorded);
                        async move {
                            *recorded.lock().expect("headers lock") = Some(headers);
                            Json(serde_json::json!({"requested_capabilities": ["read"]}))
                        }
                    })
                    .put(|| async { StatusCode::NO_CONTENT }),
                ),
        )
        .await
        .expect("auth service");
    });
    let root =
        std::env::temp_dir().join(format!("fideslayer-token-profile-{}", std::process::id()));
    let settings = token_profile_test_settings(root.join("artifacts"), format!("http://{address}"));
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("registry listener");
    let registry_address = listener.local_addr().expect("registry address");
    let registry_server = tokio::spawn(async move {
        axum::serve(
            listener,
            crate::modules::api::routes::router::build_router(state),
        )
        .await
        .expect("registry service");
    });

    let response = reqwest::Client::new()
        .get(format!(
            "http://{registry_address}/api/v1/token-attribute-profile"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("profile response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let headers = captured
        .lock()
        .expect("headers lock")
        .take()
        .expect("profile request");
    assert_eq!(
        headers
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        Some("Bearer caller-token")
    );
    assert_eq!(
        headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok()),
        Some("registry-secret")
    );

    registry_server.abort();
    auth_server.abort();
}
