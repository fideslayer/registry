use axum::{http::HeaderMap, Json};

/// Returns the trusted principal used by workspace proxy contract tests.
pub(super) async fn verified_workspace_principal(_: HeaderMap) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "user_id": "internal-ofek", "auth0_sub": "auth0|ofek", "email": null,
        "email_verified": true, "workspace_ids": []
    }))
}
