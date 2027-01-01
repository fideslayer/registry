#[test]
fn a_failed_owner_name_lookup_keeps_the_review_without_a_name() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t2");
    // Only the owner-name query reads `reports`, so only that lookup fails.
    db.batch_execute("ALTER TABLE reports RENAME TO reports_gone")
        .expect("reports renamed");
    let (start, review) = actors(&mut db, "run-1");
    assert_eq!(start, None);
    let review = review.expect("review is kept");
    assert_eq!(review.subject, OWNER);
    assert_eq!(review.via, Some("agent"));
    assert_eq!(review.subject_name, None);
}
