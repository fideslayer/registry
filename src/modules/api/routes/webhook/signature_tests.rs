use super::*;

const SECRET: &str = "webhook-secret";
const BODY: &[u8] = br#"{"action":"opened"}"#;

fn signed(secret: &str, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

#[test]
fn missing_secret_turns_the_webhook_off() {
    let signature = signed(SECRET, BODY);
    assert_eq!(
        check_signature(None, Some(&signature), BODY),
        Err(StatusCode::NOT_FOUND)
    );
    assert_eq!(
        check_signature(Some(""), Some(&signature), BODY),
        Err(StatusCode::NOT_FOUND)
    );
}

#[test]
fn valid_signature_passes() {
    let signature = signed(SECRET, BODY);
    assert_eq!(
        check_signature(Some(SECRET), Some(&signature), BODY),
        Ok(())
    );
}

#[test]
fn invalid_or_missing_signature_is_unauthorized() {
    let signature = signed(SECRET, BODY);
    assert_eq!(
        check_signature(Some(SECRET), Some(&signed("other", BODY)), BODY),
        Err(StatusCode::UNAUTHORIZED)
    );
    assert_eq!(
        check_signature(Some(SECRET), Some(&signature), b"tampered"),
        Err(StatusCode::UNAUTHORIZED)
    );
    assert_eq!(
        check_signature(Some(SECRET), None, BODY),
        Err(StatusCode::UNAUTHORIZED)
    );
    assert_eq!(
        check_signature(Some(SECRET), Some("sha1=abcd"), BODY),
        Err(StatusCode::UNAUTHORIZED)
    );
}
