use postgres::Client;

use super::migrations;
use super::service_tests::test_database;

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
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        5
    );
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
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        5
    );
}

#[test]
fn system_names_are_unique_per_workspace_and_can_be_reused_elsewhere() {
    let mut db = test_database();
    migrations::run(&mut db).expect("schema migration");

    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"workspace-one--checkout",
            &"Checkout",
            &"workspace-one",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("first workspace system");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"workspace-one--billing",
            &"Billing",
            &"workspace-one",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("second system in first workspace");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"workspace-two--checkout",
            &"Checkout",
            &"workspace-two",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("matching name in a different workspace");

    assert!(db
        .execute(
            "UPDATE systems SET name = $1 WHERE id = $2",
            &[&"Checkout", &"workspace-one--billing"],
        )
        .is_err());
}

fn scalar_i64(db: &mut Client, query: &str) -> i64 {
    db.query_one(query, &[])
        .expect("scalar query")
        .try_get(0)
        .expect("scalar result")
}
