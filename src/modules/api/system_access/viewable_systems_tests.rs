use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use axum::{http::HeaderMap, routing::post, Json, Router};
use serde_json::{json, Value};

use super::super::service::{
    save_system_for_test, viewable_system_ids, AppState, Settings, UserManagementSettings,
};
use super::test_database_url;
use super::{ApprovalScope, PrGateApproval, System};

include!("../token_attribute_profile/test_settings.rs");

const VIEWABLE: &str = "00000000-0000-0000-0000-0000000000d1";
const HIDDEN: &str = "00000000-0000-0000-0000-0000000000d2";

#[tokio::test(flavor = "multi_thread")]
async fn repeated_systems_are_decided_once_each() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let routes = Router::new().route(
        "/v1/authorize",
        post(move |Json(body): Json<Value>| {
            counted.fetch_add(1, Ordering::SeqCst);
            async move { Json(json!({"allow": body["resource"]["resource_id"] == VIEWABLE})) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let auth = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, routes).await.expect("serve") });
    let artifacts = std::env::temp_dir().join("viewable-systems");
    let state = AppState::new(token_profile_test_settings(
        artifacts,
        format!("http://{auth}"),
    ))
    .expect("state");
    for id in [VIEWABLE, HIDDEN] {
        let system = System {
            id: id.into(),
            name: id.into(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        };
        save_system_for_test(&state, &system).expect("system");
    }
    let mut headers = HeaderMap::new();
    headers.insert("authorization", "Bearer user".parse().expect("header"));

    let ids = [VIEWABLE, HIDDEN, VIEWABLE, VIEWABLE, HIDDEN];
    let viewable = viewable_system_ids(&state, &headers, ids)
        .await
        .expect("decisions");

    assert_eq!(viewable.into_iter().collect::<Vec<_>>(), [VIEWABLE]);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
