const SCOPED_SYSTEM_ID: &str = "00000000-0000-0000-0000-0000000000a1";

#[test]
fn a_report_saved_with_a_scoped_token_origin_stores_its_origin_row() {
    let mut db = test_database();
    migrations::run(&mut db).expect("all migrations apply");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (($1::text)::uuid, $2, $3, $4)",
        &[&SCOPED_SYSTEM_ID, &"Scoped", &"workspace-main", &"2026-12-20T00:00:00Z"],
    )
    .expect("system");
    let report = super::service::Report {
        id: "report-scoped".to_string(),
        system_id: SCOPED_SYSTEM_ID.to_string(),
        name: "Scoped report".to_string(),
        description: None,
        template: serde_json::json!({"blocks": []}),
        created_at: "t0".to_string(),
        updated_at: "t0".to_string(),
        deleted_at: None,
    };
    super::service::save_report(&mut db, &report).expect("Report saved");
    let origin = WriteOrigin::scoped_token();

    insert_origin(&mut db, RecordType::Report, &report.id, "subject-1", &origin, "t0")
        .expect("scoped token origin stored");

    assert_eq!(
        load_origin(&mut db, RecordType::Report, &report.id).unwrap(),
        Some(origin)
    );
}

#[test]
fn a_run_created_with_a_scoped_token_origin_stores_its_origin_row() {
    let mut db = test_database();
    migrations::run(&mut db).expect("all migrations apply");
    let origin = WriteOrigin::scoped_token();

    insert_origin(&mut db, RecordType::Run, "run-scoped", "subject-1", &origin, "t0")
        .expect("scoped token origin stored");

    assert_eq!(
        load_origin(&mut db, RecordType::Run, "run-scoped").unwrap(),
        Some(origin)
    );
}

#[test]
fn the_credential_type_check_still_rejects_other_values() {
    let mut db = test_database();
    migrations::run(&mut db).expect("all migrations apply");
    let mut bad = WriteOrigin::scoped_token();
    bad.credential_type = "password".to_string();
    assert!(insert_origin(&mut db, RecordType::Report, "r-2", "u", &bad, "t").is_err());
}
