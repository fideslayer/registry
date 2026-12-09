// Not-applicable record via the Gateway's signed identity (no bearer): POST /systems/{id}/pr-validations/not-applicable

use crate::modules::api::service::systems_service::pr_validations::record_not_applicable;

#[tokio::test(flavor = "multi_thread")]
async fn signed_record_request_is_not_refused_as_unauthenticated() {
    let routes = service_action_route("gw-owner", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "record-signed");

    let error = record_not_applicable(
        axum::extract::State(Arc::clone(&state)),
        Path("00000000-0000-0000-0000-0000000000c1".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-owner", "workspace-main", now(), "rc1"),
        Json(serde_json::from_value(serde_json::json!({
            "pr_number": 159,
            "head_sha": "6db6151d59153b95e0aae29aa285d059a9689395",
            "reason": "signed gateway record test"
        }))
        .expect("record request")),
    )
    .await
    .expect_err("unknown system is refused after the signed identity is accepted");
    assert!(!matches!(error, ApiError::Unauthorized));
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn unsigned_record_request_is_unauthorized() {
    let routes = service_action_route("gw-owner", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "record-unsigned");

    let error = record_not_applicable(
        axum::extract::State(Arc::clone(&state)),
        Path("00000000-0000-0000-0000-0000000000c1".to_string()),
        HeaderMap::new(),
        Json(serde_json::from_value(serde_json::json!({
            "pr_number": 159,
            "head_sha": "6db6151d59153b95e0aae29aa285d059a9689395",
            "reason": "unsigned record test"
        }))
        .expect("record request")),
    )
    .await
    .expect_err("no bearer and no signed identity");
    assert!(matches!(error, ApiError::Unauthorized));
    server.abort();
    drop_state(state);
}
