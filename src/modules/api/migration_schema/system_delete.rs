use super::test_database;

#[test]
fn system_delete_migration_preserves_existing_ownership_and_report_audit() {
    let mut db = test_database();
    let migrations = refinery::load_sql_migrations("migrations").unwrap();
    refinery::Runner::new(&migrations)
        .set_target(refinery::Target::Version(16))
        .run(&mut db)
        .expect("prior deployed schema");
    db.batch_execute("INSERT INTO systems (id, name, workspace_id, created_at)
        VALUES ('00000000-0000-0000-0000-000000000001', 'Existing', 'workspace-main', 'original');
        INSERT INTO reports (id, system_id, data, created_at, updated_at, deleted_at)
        VALUES ('report', '00000000-0000-0000-0000-000000000001', '{\"audit\":true}', 'created', 'updated', 'deleted');")
        .unwrap();
    let before: String = db
        .query_one("SELECT row_to_json(reports)::text FROM reports", &[])
        .unwrap()
        .get(0);
    super::migrations::run(&mut db).expect("upgrade existing data");
    super::migrations::run(&mut db).expect("idempotent migration");
    assert!(db
        .query_one("SELECT deleted_at IS NULL FROM systems", &[])
        .unwrap()
        .get::<_, bool>(0));
    let after: String = db
        .query_one("SELECT row_to_json(reports)::text FROM reports", &[])
        .unwrap()
        .get(0);
    assert_eq!(before, after);
    assert_eq!(
        db.query_one(
            "SELECT count(*) FROM pg_constraint WHERE confrelid='systems'::regclass",
            &[]
        )
        .unwrap()
        .get::<_, i64>(0),
        4,
        "all ownership foreign keys retained"
    );
}
