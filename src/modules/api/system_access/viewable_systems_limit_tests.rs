use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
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
async fn concurrent_list_requests_share_one_decision_limit() {
    // Must match PARALLEL_DECISIONS in viewable_systems.rs.
    const LIMIT: usize = 8;
    let in_flight = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let (flight, top) = (Arc::clone(&in_flight), Arc::clone(&peak));
    let routes = Router::new().route(
        "/v1/authorize",
        post(move |Json(_body): Json<Value>| {
            let (flight, top) = (Arc::clone(&flight), Arc::clone(&top));
            async move {
                let now = flight.fetch_add(1, Ordering::SeqCst) + 1;
                top.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(50)).await;
                flight.fetch_sub(1, Ordering::SeqCst);
                Json(json!({"allow": true}))
            }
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
    let ids: Vec<String> = std::iter::repeat_with(|| Uuid::new_v4().to_string())
        .take(3 * LIMIT)
        .collect();
    for id in &ids {
        let system = System {
            id: id.clone(),
            name: id.clone(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        };
        save_system_for_test(&state, &system).expect("system");
    }
    let mut headers = HeaderMap::new();
    headers.insert("authorization", "Bearer user".parse().expect("header"));

    let requests = std::iter::repeat_with(|| {
        viewable_system_ids(&state, &headers, ids.iter().map(String::as_str))
    })
    .take(3);
    let results = futures_util::future::join_all(requests).await;
    let observed = peak.load(Ordering::SeqCst);
    // Remove the test root before any assert can panic, so a failure leaves nothing behind.
    std::fs::remove_dir_all(&artifacts).expect("test root removed");
    for result in results {
        assert_eq!(result.expect("decisions").len(), ids.len());
    }
    assert!(observed >= 1, "no decision reached the Auth Service");
    assert!(
        observed <= LIMIT,
        "{observed} decisions in flight across requests, limit is {LIMIT}"
    );
}
