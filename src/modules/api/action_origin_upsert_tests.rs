#[test]
fn a_later_review_replaces_the_stored_review_origin() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    let first = WriteOrigin::unknown();
    let second = WriteOrigin {
        channel: "api".to_string(),
        credential_type: "api_token".to_string(),
        client: "tok-1".to_string(),
        actor: "unverified".to_string(),
    };
    insert_origin(&mut db, RecordType::RunReview, "run-9", "u", &first, "t1").expect("first review");
    insert_origin(&mut db, RecordType::RunReview, "run-9", "u", &second, "t2").expect("second review");
    assert_eq!(load_origin(&mut db, RecordType::RunReview, "run-9").unwrap(), Some(second));
    assert_eq!(load_origin(&mut db, RecordType::Run, "run-9").unwrap(), None);
}
