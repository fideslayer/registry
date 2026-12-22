use super::attribution_test_support::start;
use axum::http::StatusCode;

#[tokio::test]
async fn authenticated_route_rejects_unverified_and_credential_bearing_payloads() {
    let (url, logs, servers) = start().await;
    let client = reqwest::Client::new();
    let event =
        serde_json::json!({"failure":"consent_required", "auth0Domain":"tenant.example.test"});
    for token in [None, Some("invalid-token")] {
        let mut request = client.post(&url).json(&event);
        if let Some(value) = token {
            request = request.bearer_auth(value);
        }
        assert_eq!(
            request.send().await.expect("response").status(),
            StatusCode::UNAUTHORIZED
        );
    }
    let response = client
        .post(&url)
        .bearer_auth("test-token")
        .header("Cookie", "private=secret")
        .json(&event)
        .send()
        .await
        .expect("cookie response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let mut spoofed = event;
    spoofed["userId"] = serde_json::json!("client-supplied-user");
    let response = client
        .post(&url)
        .bearer_auth("test-token")
        .json(&spoofed)
        .send()
        .await
        .expect("spoof response");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let response = client
        .post(&url)
        .bearer_auth("test-token")
        .header("content-type", "application/json")
        .body("x".repeat(1025))
        .send()
        .await
        .expect("oversize response");
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let output = String::from_utf8(logs.0.lock().expect("logs").clone()).expect("UTF-8 logs");
    for private in [
        "private=secret",
        "client-supplied-user",
        "invalid-token",
        "tenant.example.test",
    ] {
        assert!(!output.contains(private), "{private} reached the log");
    }
    assert!(!output.contains("untrusted_client_report"));
    for server in servers {
        server.abort();
    }
}

#[tokio::test]
async fn authenticated_route_logs_only_verified_internal_identity_and_allowlisted_event() {
    let (url, logs, servers) = start().await;
    let response = reqwest::Client::new()
        .post(url)
        .bearer_auth("test-token")
        .json(&serde_json::json!({
            "failure":"consent_required", "auth0Domain":"tenant.example.test",
            "tokenPurpose":"assistant", "correlationId":"a66d5552-13c1-4e76-aaf9-74cc1d457451"
        }))
        .send()
        .await
        .expect("attributed response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let output = String::from_utf8(logs.0.lock().expect("logs").clone()).expect("UTF-8 logs");
    for expected in [
        "trusted-internal-user",
        "untrusted_client_report",
        "identity_verified=true",
        "assistant",
        "a66d5552-13c1-4e76-aaf9-74cc1d457451",
    ] {
        assert!(output.contains(expected), "missing {expected}: {output}");
    }
    for secret in [
        "test-token",
        "test-key",
        "private@example.test",
        "auth0|private-subject",
    ] {
        assert!(!output.contains(secret));
    }
    for server in servers {
        server.abort();
    }
}
