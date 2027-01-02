use postgres::Client;

use super::migrations;
use super::service_tests::test_database;

#[path = "../migration_schema/clean_database.rs"]
/// Verifies clean-database migration application and idempotency.
mod migration_clean_database;
#[path = "../migration_schema/flow_instructions.rs"]
/// Verifies the Flow instructions data migration.
mod migration_flow_instructions;
#[path = "../migration_schema/legacy_initial_schema.rs"]
/// Verifies adoption of the prior initial `PostgreSQL` schema.
mod migration_legacy_initial_schema;
#[path = "../migration_schema/system_delete.rs"]
mod migration_system_delete;
#[path = "../migration_schema/workspace_delete_indexes.rs"]
mod migration_workspace_delete_indexes;
include!("../system_data/name_uniqueness.rs");
#[path = "run_artifacts.rs"]
/// Verifies the `run_artifacts` table shape from its migration.
mod run_artifacts_migration;
#[path = "system_uuid.rs"]
/// Verifies conversion of legacy System references to native UUIDs.
mod system_uuid_migration;
include!("../action_origin/tests/write_origin_tests.rs");
include!("../action_origin/tests/actor_names_tests.rs");
include!("../action_origin/store_tests.rs");
include!("../action_origin/tests/run_actor_tests.rs");
include!("../action_origin/tests/upsert_tests.rs");
include!("../action_origin/tests/principal_tests.rs");
include!("../action_origin/tests/scoped_token_origin_tests.rs");
include!("../action_origin/tests/owner_name/fixtures.rs");
include!("../action_origin/tests/owner_name_tests.rs");
include!("../action_origin/tests/owner_name/lookup_failure_tests.rs");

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
