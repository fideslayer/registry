use super::{migrations, scalar_i64, test_database};

#[test]
fn migrations_apply_to_clean_postgres_database_and_are_idempotent() {
    let mut db = test_database();

    migrations::run(&mut db).expect("initial migration");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[&"flow-1", &"{}", &"2026-01-01T00:00:00Z"],
    )
    .expect("seed existing data");
    migrations::run(&mut db).expect("repeat migration");

    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM flows"), 1);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM reports"), 0);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM run_suites"), 0);
    assert!(db
        .query_one("SELECT to_regclass('public.validations') IS NULL", &[])
        .expect("validation table lookup")
        .get::<_, bool>(0));
    assert!(db
        .query_one("SELECT to_regclass('public.release_checks') IS NULL", &[])
        .expect("release-check table lookup")
        .get::<_, bool>(0));
    assert_eq!(
        scalar_i64(
            &mut db,
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_name = 'entity_versions'",
        ),
        1
    );
    assert!(db
        .query_one("SELECT to_regclass('public.schedules') IS NULL", &[])
        .expect("schedule table lookup")
        .get::<_, bool>(0));
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        38
    );
}
