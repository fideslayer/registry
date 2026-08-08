use super::migrations;

#[test]
fn migrations_apply_to_clean_database_and_are_idempotent() {
    let mut db = rusqlite::Connection::open_in_memory().expect("in-memory db");

    migrations::run(&mut db).expect("initial migration");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES (?1, ?2, ?3)",
        rusqlite::params!["flow-1", "{}", "2026-01-01T00:00:00Z"],
    )
    .expect("seed existing data");
    migrations::run(&mut db).expect("repeat migration");

    let flow_count: i64 = db
        .query_row("SELECT COUNT(*) FROM flows", [], |row| row.get(0))
        .expect("count migrated data");
    let migration_count: i64 = db
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("count migration history");

    assert_eq!(flow_count, 1);
    assert_eq!(migration_count, 1);
}

#[test]
fn migrations_adopt_existing_initial_schema() {
    let mut db = rusqlite::Connection::open_in_memory().expect("in-memory db");
    db.execute_batch(include_str!("../../../migrations/V1__initial_schema.sql"))
        .expect("legacy initial schema");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES (?1, ?2, ?3)",
        rusqlite::params!["existing-flow", "{}", "2026-01-01T00:00:00Z"],
    )
    .expect("seed legacy data");

    migrations::run(&mut db).expect("adopt existing initial schema");

    let flow_count: i64 = db
        .query_row("SELECT COUNT(*) FROM flows", [], |row| row.get(0))
        .expect("count preserved flow data");
    let migration_count: i64 = db
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("count migration history");

    assert_eq!(flow_count, 1);
    assert_eq!(migration_count, 1);
}
