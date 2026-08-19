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
    assert!(db
        .query_one("SELECT to_regclass('public.schedules') IS NULL", &[])
        .expect("schedule table lookup")
        .get::<_, bool>(0));
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        14
    );
}

#[test]
fn migrations_backfill_a_legacy_flow_json_payload() {
    let mut db = test_database();
    migrations::run(&mut db).expect("initial migration");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[
            &"legacy-flow",
            &r#"{"id":"legacy-flow","name":"Checkout","skill":"Complete checkout","created_at":"2026-01-01T00:00:00Z"}"#,
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed legacy flow");
    let backfill_migration_version: i32 = 14;
    db.execute(
        "DELETE FROM refinery_schema_history WHERE version = $1",
        &[&backfill_migration_version],
    )
    .expect("make the backfill migration pending");

    migrations::run(&mut db).expect("backfill migration");

    let data = scalar_string(&mut db, "SELECT data FROM flows WHERE id = 'legacy-flow'");
    let flow: crate::modules::api::service::Flow =
        serde_json::from_str(&data).expect("backfilled Flow JSON");
    assert_eq!(
        flow.mermaid_flowchart,
        "flowchart TD\n    Start --> Flow[\"Checkout\"] --> Complete"
    );
    crate::modules::api::service::flows_route_service::flowchart::validate_mermaid_flowchart(
        &flow.mermaid_flowchart,
    )
    .expect("backfilled source is valid");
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

    migrations::run(&mut db).expect("adopt existing initial schema");

    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM flows"), 1);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM reports"), 0);
    assert!(db
        .query_one("SELECT to_regclass('public.schedules') IS NULL", &[])
        .expect("schedule table lookup")
        .get::<_, bool>(0));
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        14
    );
}
