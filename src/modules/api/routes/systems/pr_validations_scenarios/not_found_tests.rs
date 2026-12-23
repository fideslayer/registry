use super::super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};

#[tokio::test(flavor = "multi_thread")]
async fn verdict_for_a_linked_system_missing_its_row_is_not_found() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    // Foreign keys are off for this one connection only, so the link can outlive its System row.
    // Setting `session_replication_role` needs a superuser; the assert makes a non-superuser fail clearly.
    state
        .with_db(|db| {
            let is_superuser: bool = db
                .query_one(
                    "SELECT rolsuper FROM pg_roles WHERE rolname = current_user",
                    &[],
                )?
                .get(0);
            assert!(is_superuser, "the test database user must be a superuser");
            db.batch_execute("SET session_replication_role = replica")?;
            let deleted = db.execute("DELETE FROM systems WHERE id::text = $1", &[&SYSTEM_ID]);
            // Reset the role even when the delete failed, and report the delete error first.
            let reset = db.batch_execute("SET session_replication_role = origin");
            deleted?;
            reset?;
            Ok(())
        })
        .expect("system row removed");
    let (status, _body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, reqwest::StatusCode::NOT_FOUND);
}
