use super::super::pr_validations_test_support::{fixture, fixture_with_web_app_url};
use hmac::{Hmac, KeyInit, Mac};
use reqwest::StatusCode;
use sha2::Sha256;

fn sign(secret: &str, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

/// Sends one signed webhook delivery and returns the status it gets.
async fn deliver(url: &str, event: &str, body: &'static [u8], signature: String) -> StatusCode {
    reqwest::Client::new()
        .post(url)
        .header("x-github-event", event)
        .header("x-hub-signature-256", signature)
        .body(body)
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test(flavor = "multi_thread")]
async fn webhook_route_checks_the_signature_and_answers_each_event() {
    let (state, base) = fixture().await;
    let secret = state.webhook_secret.clone().unwrap_or_default();
    let url = format!("{base}/github/webhook");
    let ping: &'static [u8] = br#"{"zen":"ok"}"#;
    let ignored: &'static [u8] = br#"{"action":"closed"}"#;
    assert_eq!(
        deliver(&url, "ping", ping, "sha256=00".to_string()).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        deliver(&url, "ping", ping, sign(&secret, ping)).await,
        StatusCode::OK
    );
    assert_eq!(
        deliver(&url, "pull_request", ignored, sign(&secret, ignored)).await,
        StatusCode::ACCEPTED
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn webhook_route_is_not_found_when_the_secret_is_unset() {
    let (_state, base) = fixture_with_web_app_url(None, None).await;
    let url = format!("{base}/github/webhook");
    let ping: &'static [u8] = br#"{"zen":"ok"}"#;
    assert_eq!(
        deliver(&url, "ping", ping, sign("unused", ping)).await,
        StatusCode::NOT_FOUND
    );
}
