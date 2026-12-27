use super::*;

#[path = "seed.rs"]
mod seed;
#[path = "test_case.rs"]
mod test_case;

pub(super) const ALLOWED_SYSTEM: &str = "00000000-0000-0000-0000-000000000010";
pub(super) const DENIED_SYSTEM: &str = "00000000-0000-0000-0000-000000000020";

pub(super) async fn spawn_authorize_only_auth_service(
) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    use axum::{routing::post, Json, Router};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new()
                .route(
                    "/v1/authorize",
                    post(|Json(body): Json<serde_json::Value>| async move {
                        let resource_id = body["resource"]["resource_id"].as_str();
                        Json(serde_json::json!({"allow": resource_id == Some(ALLOWED_SYSTEM)}))
                    }),
                )
                .route(
                    "/v1/verify",
                    post(|| async {
                        Json(serde_json::json!({
                            "user_id": "viewer", "auth0_sub": "viewer", "email": null,
                            "email_verified": false, "workspace_ids": [], "workspace_roles": {},
                            "client_id": null, "credential_type": null
                        }))
                    }),
                ),
        )
        .await
        .expect("auth service");
    });
    (address, server)
}
