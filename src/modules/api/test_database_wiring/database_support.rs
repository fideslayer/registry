use postgres::{Client, NoTls};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "../api_test_database_support/cleanup.rs"]
mod api_test_database_cleanup;

static TEST_DATABASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(super) fn test_database() -> Client {
    Client::connect(&test_database_url(), NoTls).expect("PostgreSQL test database")
}

pub(super) fn test_database_url() -> String {
    let base = std::env::var("TEST_DATABASE_URL").expect(
        "TEST_DATABASE_URL must point at PostgreSQL; tests create isolated databases on that server",
    );
    std::thread::spawn(move || {
        let (prefix, _) = base
            .rsplit_once('/')
            .expect("TEST_DATABASE_URL includes a database name");
        let database_name = format!(
            "registry_test_{}_{}",
            std::process::id(),
            TEST_DATABASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        );
        let admin_url = format!("{prefix}/postgres");
        let mut admin = Client::connect(&admin_url, NoTls).expect("PostgreSQL test server");
        admin
            .batch_execute(&format!("CREATE DATABASE {database_name}"))
            .expect("create isolated PostgreSQL test database");
        api_test_database_cleanup::drop_at_process_exit(admin_url, database_name.clone());
        format!("{prefix}/{database_name}")
    })
    .join()
    .expect("test database worker did not panic")
}
