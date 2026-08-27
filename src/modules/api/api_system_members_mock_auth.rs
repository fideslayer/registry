const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";

fn member_test_root() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("fideslayer-system-members-{}", std::process::id()))
}

async fn mock_member_auth_verify(
    headers: axum::http::HeaderMap,
) -> Result<axum::Json<serde_json::Value>, axum::http::StatusCode> {
    use axum::http::{header, StatusCode};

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
    Ok(axum::Json(serde_json::json!({
        "user_id": user_id,
        "auth0_sub": format!("auth0|{user_id}"),
        "email": null,
        "email_verified": false,
        "workspace_ids": ["workspace-main"]
    })))
}
