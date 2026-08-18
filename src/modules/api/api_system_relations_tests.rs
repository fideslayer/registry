use super::migrations;
use super::service_tests::test_database;

#[test]
fn migrations_link_members_and_environments_to_persisted_systems() {
    let mut db = test_database();
    migrations::run(&mut db).expect("schema migration");
    let checkout_id =
        uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("checkout UUID");
    let absent_id =
        uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000002").expect("absent UUID");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &checkout_id,
            &"Checkout",
            &"workspace-main",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");

    db.execute(
        "INSERT INTO environments (environment_key, system_id, name, initial_prompt, created_at) VALUES ($1, $2, $3, $4, $5)",
        &[
            &"checkout-staging",
            &checkout_id,
            &"staging",
            &"Run checkout staging.",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("persist related environment");
    db.execute(
        "INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &checkout_id,
            &"owner",
            &"\"owner\"",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("persist related member");

    let missing_member_system = db.execute(
        "INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &absent_id,
            &"viewer",
            &"\"viewer\"",
            &"2026-01-01T00:00:00Z",
        ],
    );
    assert!(
        missing_member_system.is_err(),
        "system member must reference a persisted System"
    );
    let missing_system = db.execute(
        "INSERT INTO environments (environment_key, system_id, name, initial_prompt, created_at) VALUES ($1, $2, $3, $4, $5)",
        &[&"missing", &absent_id, &"staging", &"No system.", &"2026-01-01T00:00:00Z"],
    );
    assert!(
        missing_system.is_err(),
        "environment must reference a persisted System"
    );
}
