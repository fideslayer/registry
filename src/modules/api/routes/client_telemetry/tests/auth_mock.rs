use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use serde_json::{json, Value};

/// Mock Auth Service: every `test-` token is valid; `test-other` is another user.
pub(super) async fn verify(
    State(calls): State<Arc<AtomicUsize>>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    calls.fetch_add(1, Ordering::SeqCst);
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if !token.starts_with("Bearer test-") {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let subject = if token == "Bearer test-other" {
        "auth0|other"
    } else {
        "auth0|private-subject"
    };
    Ok(Json(json!({
        "user_id": "trusted-internal-user", "auth0_sub": subject,
        "email": "private@example.test", "email_verified": true, "workspace_ids": []
    })))
}
