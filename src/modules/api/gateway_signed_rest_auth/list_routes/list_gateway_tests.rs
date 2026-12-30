// List routes with gateway context: unauthenticated callers get 401, a signed context gets 200.

#[derive(Clone, Default)]
struct ListLogs(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for ListLogs {
    type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;
    fn make_writer(&'writer self) -> Self::Writer {
        self.0.make_writer()
    }

    fn make_writer_for(&'writer self, _meta: &tracing::Metadata<'_>) -> Self::Writer {
        self.make_writer()
    }
}

fn tampered_gateway_headers() -> HeaderMap {
    let mut headers =
        signed_gateway_headers(GATEWAY_SECRET, "gw-list-user", "workspace-main", now(), "list-1");
    headers.insert(
        "x-fideslayer-context-signature",
        "0".repeat(68).parse().unwrap(),
    );
    headers
}

async fn get_list(
    state: &Arc<AppState>,
    path: &str,
    headers: &HeaderMap,
) -> (StatusCode, serde_json::Value) {
    let mut builder = axum::http::Request::get(path);
    for (name, value) in headers {
        builder = builder.header(name, value);
    }
    let request = builder
        .body(axum::body::Body::empty())
        .expect("list request");
    let router = crate::modules::api::routes::router::build_router(Arc::clone(state));
    let response = tower::ServiceExt::oneshot(router, request)
        .await
        .expect("list response");
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("list body");
    (status, serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null))
}

#[tokio::test(flavor = "multi_thread")]
async fn list_routes_reject_tampered_gateway_context_with_401_and_one_warn() {
    let (auth_address, server) = spawn_auth_mock(Router::new()).await;
    let state = state_for(auth_address, "gateway-list-tampered");
    let buffer = ListLogs::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let tampered = tampered_gateway_headers();
    for path in ["/api/v1/flows", "/api/v1/runs"] {
        let (status, body) = get_list(&state, path, &tampered).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
        assert!(body["error"].as_str().is_some_and(|text| text.starts_with("unauthorized:")), "{body}");
        assert!(body["trace_id"].as_str().is_some_and(|id| !id.is_empty()), "{body}");
    }

    let logged = String::from_utf8(buffer.0.lock().expect("log buffer").clone()).expect("utf8 log");
    assert_eq!(
        logged.matches("gateway context presented but failed verification").count(),
        2,
        "one warn per list request: {logged}"
    );
    assert!(!logged.contains(&"0".repeat(68)), "signature value must not be logged");
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn list_routes_accept_a_valid_signed_gateway_context() {
    let (auth_address, server) = spawn_auth_mock(Router::new()).await;
    let state = state_for(auth_address, "gateway-list-valid");
    let headers =
        signed_gateway_headers(GATEWAY_SECRET, "gw-list-user", "workspace-main", now(), "list-2");

    for path in ["/api/v1/flows", "/api/v1/runs"] {
        let (status, _body) = get_list(&state, path, &headers).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
    server.abort();
    drop_state(state);
}
