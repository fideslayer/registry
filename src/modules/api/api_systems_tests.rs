use super::*;

#[test]
fn migrations_create_a_persistent_systems_table() {
    let mut db = rusqlite::Connection::open_in_memory().expect("in-memory db");
    run_migrations_for_test(&mut db).expect("schema migration");

    db.execute(
        "INSERT INTO systems (id, name, created_at) VALUES (?1, ?2, ?3)",
        rusqlite::params!["marketing", "Marketing", "2026-08-08T00:00:00Z"],
    )
    .expect("systems table accepts persisted System records");
}
