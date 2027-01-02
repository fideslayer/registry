use postgres::Client;

use super::{migrations, scalar_i64, test_database};

const INDEX_COUNT: &str =
    "SELECT COUNT(*) FROM pg_indexes WHERE indexname IN ('flows_system_id_idx', \
    'runs_flow_id_idx', 'run_suites_environment_system_idx', 'run_suites_flow_ids_idx')";
const ROLLBACK: &str = include_str!("../../../../migrations/workspace_delete/V38_rollback.sql");
/// The operator's concurrent builds from the V38 header, one statement each.
const CONCURRENT_BUILDS: [&str; 4] = [
    "CREATE INDEX CONCURRENTLY IF NOT EXISTS flows_system_id_idx ON flows ((data::jsonb ->> 'system_id'))",
    "CREATE INDEX CONCURRENTLY IF NOT EXISTS runs_flow_id_idx ON runs (flow_id)",
    "CREATE INDEX CONCURRENTLY IF NOT EXISTS run_suites_environment_system_idx ON run_suites ((data::jsonb #>> '{environment,system_id}'))",
    "CREATE INDEX CONCURRENTLY IF NOT EXISTS run_suites_flow_ids_idx ON run_suites USING GIN ((data::jsonb -> 'flow_ids'))",
];

fn index_count(db: &mut Client) -> i64 {
    scalar_i64(db, INDEX_COUNT)
}

#[test]
fn workspace_delete_indexes_prebuilt_concurrently_are_accepted_and_an_invalid_one_blocks() {
    let mut db = test_database();
    let all = refinery::load_sql_migrations("migrations").unwrap();
    refinery::Runner::new(&all)
        .set_target(refinery::Target::Version(37))
        .run(&mut db)
        .expect("schema before V38");
    for statement in CONCURRENT_BUILDS {
        db.execute(statement, &[])
            .expect("concurrent build outside a transaction");
    }
    db.batch_execute(
        "SET allow_system_table_mods = on; \
         UPDATE pg_index SET indisvalid = false WHERE indexrelid = 'runs_flow_id_idx'::regclass",
    )
    .expect("mark one build as failed");
    // Refinery's error text drops the server's message, so the proof is that V38 is not recorded.
    migrations::run(&mut db).expect_err("V38 must refuse an INVALID index");
    assert_eq!(
        scalar_i64(
            &mut db,
            "SELECT COUNT(*) FROM refinery_schema_history WHERE version = 38"
        ),
        0
    );
    assert_eq!(index_count(&mut db), 4);

    db.batch_execute("DROP INDEX runs_flow_id_idx")
        .expect("drop the invalid index");
    db.execute(CONCURRENT_BUILDS[1], &[])
        .expect("rebuild it concurrently");
    migrations::run(&mut db).expect("V38 accepts the rebuilt indexes");
    assert_eq!(index_count(&mut db), 4);
}

#[test]
fn workspace_delete_indexes_refuse_a_populated_database_without_prebuilt_indexes() {
    let mut db = test_database();
    let all = refinery::load_sql_migrations("migrations").unwrap();
    refinery::Runner::new(&all)
        .set_target(refinery::Target::Version(37))
        .run(&mut db)
        .expect("schema before V38");
    db.batch_execute(
        "INSERT INTO flows (id, data, created_at) VALUES ('flow-1', '{}', '2026-01-01T00:00:00Z')",
    )
    .expect("one flow row");
    // Refinery drops the server message, so the proof is that V38 is not recorded and no index exists.
    migrations::run(&mut db).expect_err("V38 must not build over populated tables unprepared");
    assert_eq!(
        scalar_i64(
            &mut db,
            "SELECT COUNT(*) FROM refinery_schema_history WHERE version = 38"
        ),
        0
    );
    assert_eq!(index_count(&mut db), 0);
}

#[test]
fn workspace_delete_index_rollback_removes_the_indexes_and_v38_applies_again() {
    let mut db = test_database();
    migrations::run(&mut db).expect("migrations through V38");
    assert_eq!(index_count(&mut db), 4);

    db.batch_execute(ROLLBACK).expect("run the V38 rollback");
    assert_eq!(index_count(&mut db), 0);
    assert_eq!(
        scalar_i64(
            &mut db,
            "SELECT COUNT(*) FROM refinery_schema_history WHERE version = 38"
        ),
        0
    );

    migrations::run(&mut db).expect("V38 applies again after the rollback");
    assert_eq!(index_count(&mut db), 4);
}
