use axum::http::HeaderMap;

use super::UserManagementSettings;

pub(crate) fn auth_headers(token: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {token}")
            .parse()
            .expect("authorization header"),
    );
    headers
}

pub(crate) fn auth_test_settings() -> UserManagementSettings {
    UserManagementSettings {
        auth_service_url: "http://127.0.0.1:8788".to_string(),
        auth_service_api_key: "registry-secret".to_string(),
    }
}
