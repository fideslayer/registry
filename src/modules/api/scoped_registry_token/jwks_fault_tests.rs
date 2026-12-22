use super::*;

#[tokio::test]
async fn an_unreachable_jwks_is_our_fault_also_during_the_cooldown() {
    let _guard = process_state_guard().await;
    *lock_cache() = None;
    let client = reqwest::Client::new();
    for _ in 0..2 {
        let result = public_key_for_kid(&client, "http://127.0.0.1:1/jwks", "unknown").await;
        assert!(matches!(result, Err(ApiError::SignInUnavailable)));
    }
    *lock_cache() = None;
}
