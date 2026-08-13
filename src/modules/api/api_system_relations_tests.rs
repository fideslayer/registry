use super::migrations;
use super::service_tests::test_database;

#[test]
fn migrations_link_members_and_environments_to_persisted_systems() {
    let mut db = test_database();
    migrations::run(&mut db).expect("schema migration");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"checkout",
            &"Checkout",
            &"workspace-main",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");

    db.execute(
        "INSERT INTO environments (id, system_id, name, initial_prompt, site_url, created_at) VALUES ($1, $2, $3, $4, $5, $6)",
        &[&"checkout-staging", &"checkout", &"staging", &"Run checkout staging.", &"https://staging.example.test", &"2026-01-01T00:00:00Z"],
    )
    .expect("persist related environment");
    db.execute(
        "INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)",
        &[&"checkout", &"owner", &"\"owner\"", &"2026-01-01T00:00:00Z"],
    )
    .expect("persist related member");

    let missing_member_system = db.execute(
        "INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)",
        &[&"absent", &"viewer", &"\"viewer\"", &"2026-01-01T00:00:00Z"],
    );
    assert!(
        missing_member_system.is_err(),
        "system member must reference a persisted System"
    );
    let missing_system = db.execute(
        "INSERT INTO environments (id, system_id, name, initial_prompt, created_at) VALUES ($1, $2, $3, $4, $5)",
        &[&"missing", &"absent", &"staging", &"No system.", &"2026-01-01T00:00:00Z"],
    );
    assert!(
        missing_system.is_err(),
        "environment must reference a persisted System"
    );
}
