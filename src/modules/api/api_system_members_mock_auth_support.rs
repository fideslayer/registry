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

async fn start_member_auth_service() -> (String, tokio::task::JoinHandle<()>) {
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
    (format!("http://{address}"), server)
}
