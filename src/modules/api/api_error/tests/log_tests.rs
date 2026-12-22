use std::sync::Arc;

use axum::{routing::get, Router};
use tower::ServiceExt;

use crate::modules::api::service::ApiError;

#[tokio::test]
async fn a_server_fault_is_logged_once_with_its_cause_and_ids() {
    let path = std::env::temp_dir().join(format!("registry-log-{}", uuid::Uuid::new_v4()));
    let sink = Arc::new(std::fs::File::create(&path).expect("log file"));
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(sink)
        .finish();
    let _default = tracing::subscriber::set_default(subscriber);
    let router = Router::new()
        .route(
            "/fail",
            get(|| async { ApiError::Migration("cause-marker".to_string()) }),
        )
        .layer(crate::telemetry::trace_layer());
    let request = axum::http::Request::get("/fail")
        .body(axum::body::Body::empty())
        .expect("request");
    let response = router.oneshot(request).await.expect("response");
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body: serde_json::Value = serde_json::from_slice(&body).expect("json");
    let log = std::fs::read_to_string(&path).expect("log text");
    std::fs::remove_file(&path).expect("remove log");
    let errors: Vec<&str> = log.lines().filter(|line| line.contains("ERROR")).collect();
    assert_eq!(errors.len(), 1, "{log}");
    assert!(errors[0].contains("request{"), "inside the request span");
    assert!(errors[0].contains("cause-marker") && errors[0].contains("span_id="));
    assert!(errors[0].contains(body["trace_id"].as_str().expect("trace_id")));
}

#[tokio::test]
async fn logs_hold_no_stored_values_or_upstream_body() {
    let path = std::env::temp_dir().join(format!("registry-log-{}", uuid::Uuid::new_v4()));
    let sink = Arc::new(std::fs::File::create(&path).expect("log file"));
    let subscriber = tracing_subscriber::fmt().with_writer(sink).finish();
    let _default = tracing::subscriber::set_default(subscriber);
    let parse = serde_json::from_str::<u32>("\"secret-value\"").expect_err("not a number");
    drop(axum::response::IntoResponse::into_response(ApiError::from(parse)));
    let upstream = axum::http::Response::new("secret-page");
    let text = super::super::upstream_message(upstream.into()).await;
    assert!(!text.expect("text").contains("secret-page"));
    let log = std::fs::read_to_string(&path).expect("log text");
    std::fs::remove_file(&path).expect("remove log");
    assert!(log.contains("request rejected") && !log.contains("secret-"), "{log}");
}
