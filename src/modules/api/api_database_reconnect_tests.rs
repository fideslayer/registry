use super::*;

#[test]
fn with_db_reconnects_after_the_server_closes_the_connection() {
    let root = std::env::temp_dir().join(format!("fideslayer-db-reconnect-{}", std::process::id()));
    let settings =
        token_profile_test_settings(root.join("artifacts"), "http://127.0.0.1:9".to_string());
    let state = AppState::new(settings).expect("state");

    // Another session ends the backend while this client is idle, like a server idle close.
    let pid: i32 = state
        .with_db(|db| Ok(db.query_one("SELECT pg_backend_pid()", &[])?.get(0)))
        .expect("backend pid");
    let mut admin =
        postgres::Client::connect(&state.settings.database_url, postgres::NoTls).expect("admin");
    admin
        .execute("SELECT pg_terminate_backend($1)", &[&pid])
        .expect("terminate");
    std::thread::sleep(std::time::Duration::from_millis(200));
    state.lock_db().expect("lock").mark_idle();

    state
        .with_db(|db| Ok(db.batch_execute("SELECT 1")?))
        .expect("query after reconnect");
}
