// Not-applicable switch via the Gateway's signed identity (no bearer): PUT/GET /settings/not-applicable

use crate::modules::api::service::settings_route::validation_toggle::{
    get_not_applicable_setting, put_not_applicable_setting, NotApplicableSetting,
};

/// Auth Service roles for the signed subjects: `gw-owner` owns `workspace-main`, `gw-member` does not.
fn switch_roles_route() -> Router {
    Router::new().route(
        "/v1/workspace-roles",
        post(
            |headers: HeaderMap, Json(body): Json<serde_json::Value>| async move {
                if headers
                    .get("x-auth-service-key")
                    .and_then(|value| value.to_str().ok())
                    != Some(SERVICE_KEY)
                {
                    return Err(StatusCode::UNAUTHORIZED);
                }
                let role = if body["user_id"] == "gw-owner" { "owner" } else { "member" };
                Ok(Json(serde_json::json!({"workspace_roles": {"workspace-main": role}})))
            },
        ),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_owner_turns_the_switch_on_and_reads_it_back() {
    let routes = service_action_route("gw-owner", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "switch-owner-on");

    let saved = put_not_applicable_setting(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-owner", "workspace-main", now(), "sw1"),
        Json(NotApplicableSetting { allow_not_applicable_validation: true }),
    )
    .await
    .expect("owner turns the switch on")
    .0;
    assert!(saved.allow_not_applicable_validation);

    let read = get_not_applicable_setting(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-owner", "workspace-main", now(), "sw2"),
    )
    .await
    .expect("member reads the switch")
    .0;
    assert!(read.allow_not_applicable_validation);
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_member_cannot_change_the_switch() {
    let routes = service_action_route("gw-member", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "switch-member-denied");

    let error = put_not_applicable_setting(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-member", "workspace-main", now(), "sw3"),
        Json(NotApplicableSetting { allow_not_applicable_validation: true }),
    )
    .await
    .expect_err("member may not change the switch");
    assert!(matches!(error, ApiError::Forbidden));
    server.abort();
    drop_state(state);
}
