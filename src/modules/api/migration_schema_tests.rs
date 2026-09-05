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
        16
    );
}

#[test]
fn flow_instructions_migration_replaces_the_retired_skill_key() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V1__initial_schema.sql"))
        .expect("initial flow storage");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[
            &"flow-1",
            &r#"{"id":"flow-1","skill":"Verify checkout."}"#,
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("legacy flow");

    db.batch_execute(include_str!("../../../migrations/V16__flow_instructions.sql"))
        .expect("Flow instructions migration");

    assert_eq!(
        scalar_string(
            &mut db,
            "SELECT data::jsonb ->> 'instructions' FROM flows WHERE id = 'flow-1'"
        ),
        "Verify checkout."
    );
    assert!(db
        .query_one(
            "SELECT NOT (data::jsonb ? 'skill') FROM flows WHERE id = 'flow-1'",
            &[],
        )
        .expect("retired field lookup")
        .get::<_, bool>(0));
}

#[test]
fn migrations_adopt_existing_initial_postgres_schema() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V1__initial_schema.sql"))
        .expect("legacy initial schema");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[&"existing-flow", &"{}", &"2026-01-01T00:00:00Z"],
    )
    .expect("seed legacy data");
    db.execute(
        "INSERT INTO release_checks (id, data, created_at) VALUES ($1, $2, $3)",
        &[&"legacy-run-suite", &"{}", &"2026-01-01T00:00:00Z"],
    )
    .expect("seed legacy grouped run");

    migrations::run(&mut db).expect("adopt existing initial schema");

    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM flows"), 1);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM reports"), 0);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM run_suites"), 1);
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
        15
    );
}
