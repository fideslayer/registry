use postgres::Client;

use super::migrations;
use super::service_tests::test_database;

include!("api_migrations_tests_core.rs");
include!("api_migrations_tests_system_names.rs");
include!("api_migrations_tests_system_uuid.rs");

fn scalar_i64(db: &mut Client, query: &str) -> i64 {
    db.query_one(query, &[])
        .expect("scalar query")
        .try_get(0)
        .expect("scalar result")
}

fn scalar_string(db: &mut Client, query: &str) -> String {
    db.query_one(query, &[])
        .expect("scalar query")
        .try_get(0)
        .expect("scalar result")
}
