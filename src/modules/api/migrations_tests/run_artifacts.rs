use super::{migrations, test_database};

#[test]
fn run_artifacts_migration_creates_keyed_table_with_run_reference_and_index() {
    let mut db = test_database();
    migrations::run(&mut db).expect("migrations");
    migrations::run(&mut db).expect("idempotent migration");
    let columns: i64 = db
        .query_one(
            "SELECT count(*) FROM information_schema.columns WHERE table_name = 'run_artifacts'",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(columns, 8, "run_artifacts columns");
    let constraints: i64 = db
        .query_one(
            "SELECT count(*) FROM pg_constraint
             WHERE conrelid = 'run_artifacts'::regclass AND confrelid = 'runs'::regclass AND contype = 'f'",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(constraints, 1, "run_id references runs");
    let unique_paths: i64 = db
        .query_one(
            "SELECT count(*) FROM pg_constraint
             WHERE conrelid = 'run_artifacts'::regclass AND contype IN ('u', 'p')",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(unique_paths, 2, "primary key and unique path");
    let index: i64 = db
        .query_one(
            "SELECT count(*) FROM pg_indexes WHERE indexname = 'run_artifacts_run_id_created_at_idx'",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(index, 1, "run and creation time index");
}
