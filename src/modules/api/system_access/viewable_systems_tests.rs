use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use axum::{http::HeaderMap, routing::post, Json, Router};
use serde_json::{json, Value};
use uuid::Uuid;

use super::super::service::{
    save_system_for_test, viewable_system_ids, AppState, Settings, UserManagementSettings,
};
use super::test_database_url;
use super::{ApprovalScope, PrGateApproval, System};

include!("../token_attribute_profile/test_settings.rs");

#[tokio::test(flavor = "multi_thread")]
async fn repeated_systems_are_decided_once_each() {
    // Fresh ids and a fresh artifacts folder per run, so concurrent or repeated
    // test runs sharing the test database and temp dir cannot collide.
    let viewable = Uuid::new_v4().to_string();
    let hidden = Uuid::new_v4().to_string();
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let allowed = viewable.clone();
    let routes = Router::new().route(
        "/v1/authorize",
        post(move |Json(body): Json<Value>| {
            counted.fetch_add(1, Ordering::SeqCst);
            let allowed = allowed.clone();
            async move { Json(json!({"allow": body["resource"]["resource_id"] == allowed})) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let auth = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, routes).await.expect("serve") });
    let artifacts = std::env::temp_dir().join(format!("viewable-systems-{}", Uuid::new_v4()));
    let state = AppState::new(token_profile_test_settings(
        artifacts.clone(),
        format!("http://{auth}"),
    ))
    .expect("state");
    for id in [viewable.as_str(), hidden.as_str()] {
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

    let ids = [
        viewable.as_str(),
        hidden.as_str(),
        viewable.as_str(),
        viewable.as_str(),
        hidden.as_str(),
    ];
    let visible = viewable_system_ids(&state, &headers, ids)
        .await
        .expect("decisions");

    assert_eq!(visible.into_iter().collect::<Vec<_>>(), [viewable.as_str()]);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    std::fs::remove_dir_all(&artifacts).expect("test root removed");
}
