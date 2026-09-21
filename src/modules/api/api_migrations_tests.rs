use postgres::Client;

use super::migrations;
use super::service_tests::test_database;

#[path = "migration_schema/clean_database.rs"]
/// Verifies clean-database migration application and idempotency.
mod migration_clean_database;
#[path = "migration_schema/flow_instructions.rs"]
/// Verifies the Flow instructions data migration.
mod migration_flow_instructions;
#[path = "migration_schema/legacy_initial_schema.rs"]
/// Verifies adoption of the prior initial `PostgreSQL` schema.
mod migration_legacy_initial_schema;
#[path = "migration_schema/system_delete.rs"]
mod migration_system_delete;
include!("system_name_uniqueness_tests.rs");
include!("action_origin_tests.rs");
include!("action_origin_store_tests.rs");
include!("action_origin_run_actor_tests.rs");
include!("action_origin_upsert_tests.rs");
include!("action_origin_principal_tests.rs");
#[path = "system_uuid_legacy_records_setup.rs"]
/// Inserts legacy system records used by UUID migration tests.
mod system_uuid_legacy_records_setup;
#[path = "system_uuid_legacy_schema_setup.rs"]
/// Applies the legacy schema used before the UUID migration.
mod system_uuid_legacy_schema_setup;
#[path = "system_uuid_migration_contracts.rs"]
/// Verifies UUID migration schema and projection contracts.
mod system_uuid_migration_contracts;
#[path = "system_uuid_migration_setup.rs"]
/// Creates legacy system records before applying the UUID migration.
mod system_uuid_migration_setup;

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
