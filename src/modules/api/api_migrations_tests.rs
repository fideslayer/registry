use postgres::Client;

use super::migrations;
use super::service_tests::test_database;

include!("migration_schema_tests.rs");
include!("system_name_uniqueness_tests.rs");
include!("system_uuid_migration_tests.rs");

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
