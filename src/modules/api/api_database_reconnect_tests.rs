use super::*;

#[test]
fn with_db_reconnects_after_the_server_closes_the_connection() {
    let root = std::env::temp_dir().join(format!("fideslayer-db-reconnect-{}", std::process::id()));
    let settings =
        token_profile_test_settings(root.join("artifacts"), "http://127.0.0.1:9".to_string());
    let state = AppState::new(settings).expect("state");

    // The server ends this session, so the next query sees the connection closed.
    state
        .with_db(|db| {
            let _terminated = db.batch_execute("SELECT pg_terminate_backend(pg_backend_pid())");
            Ok(())
        })
        .expect("terminate");

    state.lock_db().expect("lock").mark_idle();

    state
        .with_db(|db| Ok(db.batch_execute("SELECT 1")?))
        .expect("query after reconnect");
}
