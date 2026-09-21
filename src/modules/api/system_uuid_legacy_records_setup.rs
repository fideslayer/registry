use postgres::Client;

/// Inserts linked legacy data whose references are converted by the UUID migration.
pub(super) fn insert_legacy_system_records(db: &mut Client) {
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"sys_checkout",
            &"Checkout",
            &"workspace-main",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("legacy system");
    db.execute(
        "INSERT INTO environments (id, system_id, name, initial_prompt, created_at) VALUES ($1, $2, $3, $4, $5)",
        &[&"checkout-staging", &"sys_checkout", &"staging", &"Run checkout staging.", &"2026-01-01T00:00:00Z"],
    )
    .expect("legacy environment");
    db.execute(
        "INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"sys_checkout",
            &"owner",
            &"\"owner\"",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("legacy member");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[
            &"flow-1",
            &r#"{"id":"flow-1","system_id":"sys_checkout"}"#,
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("legacy flow");
    db.execute(
        "INSERT INTO settings (key, data) VALUES ($1, $2)",
        &[&"environment_settings", &r#"{"environments":{"checkout-staging":{"system_id":"sys_checkout","initial_prompt":"Run checkout staging."}}}"#],
    )
    .expect("legacy environment projection");
}
