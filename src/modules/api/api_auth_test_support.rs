use axum::{
    http::{HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use tokio::task::JoinHandle;

use super::UserManagementSettings;

pub(crate) const TEST_AUDIENCE: &str = "fideslayer-api";

#[expect(dead_code, reason = "Available to auth-service contract tests.")]
pub(crate) struct TestAuthService {
    pub(crate) base_url: String,
    pub(crate) task: JoinHandle<()>,
}

pub(crate) fn auth_headers(token: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {token}")
            .parse()
            .expect("authorization header"),
    );
    headers.insert(
        "x-auth-service-key",
        "test-auth-service-key".parse().expect("service key"),
    );
    headers
}

pub(crate) fn auth_test_settings() -> UserManagementSettings {
    auth_test_settings_with_url("http://127.0.0.1:1")
}

pub(crate) fn auth_test_settings_with_url(base_url: &str) -> UserManagementSettings {
    UserManagementSettings {
        auth_service_base_url: base_url.to_string(),
        auth_service_api_key: "test-auth-service-key".to_string(),
    }
}

pub(crate) fn test_jwt(sub: &str, _audience: &str, _lifetime_seconds: i64) -> String {
    format!("test-sub:{sub}")
}

#[expect(dead_code, reason = "Available to auth-service contract tests.")]
pub(crate) async fn spawn_auth_service() -> TestAuthService {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("test auth listener");
    let address = listener.local_addr().expect("test auth address");
    let app = Router::new().route("/v1/verify", post(verify));
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("test auth service");
    });
    TestAuthService {
        base_url: format!("http://{address}"),
        task,
    }
}

#[expect(dead_code, reason = "Available to auth-service contract tests.")]
async fn verify(
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer test-sub:"))
        .filter(|sub| !sub.trim().is_empty())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "unauthorized"})),
            )
        })?;
    Ok(Json(serde_json::json!({
        "user_id": token,
        "auth0_sub": token,
        "email": format!("{token}@example.com"),
        "email_verified": true,
        "workspace_ids": ["workspace-main"]
    })))
}
