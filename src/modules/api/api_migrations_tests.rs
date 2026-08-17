use postgres::Client;

use super::migrations;
use super::service_tests::test_database;

#[test]
fn migrations_apply_to_clean_postgres_database_and_are_idempotent() {
    let mut db = test_database();

    migrations::run(&mut db).expect("initial migration");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[&"flow-1", &"{}", &"2026-01-01T00:00:00Z"],
    )
    .expect("seed existing data");
    migrations::run(&mut db).expect("repeat migration");

    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM flows"), 1);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM reports"), 0);
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        11
    );
}

#[test]
fn migrations_adopt_existing_initial_postgres_schema() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V1__initial_schema.sql"))
        .expect("legacy initial schema");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[&"existing-flow", &"{}", &"2026-01-01T00:00:00Z"],
    )
    .expect("seed legacy data");

    migrations::run(&mut db).expect("adopt existing initial schema");

    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM flows"), 1);
    assert_eq!(scalar_i64(&mut db, "SELECT COUNT(*) FROM reports"), 0);
    assert_eq!(
        scalar_i64(&mut db, "SELECT COUNT(*) FROM refinery_schema_history"),
        11
    );
}

#[test]
fn system_names_are_unique_per_workspace_and_can_be_reused_elsewhere() {
    let mut db = test_database();
    migrations::run(&mut db).expect("schema migration");

    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (($1::text)::uuid, $2, $3, $4)",
        &[
            &"00000000-0000-0000-0000-000000000011",
            &"Checkout",
            &"workspace-one",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("first workspace system");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (($1::text)::uuid, $2, $3, $4)",
        &[
            &"00000000-0000-0000-0000-000000000012",
            &"Billing",
            &"workspace-one",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("second system in first workspace");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (($1::text)::uuid, $2, $3, $4)",
        &[
            &"00000000-0000-0000-0000-000000000013",
            &"Checkout",
            &"workspace-two",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("matching name in a different workspace");

    assert!(db
        .execute(
            "UPDATE systems SET name = $1 WHERE id = $2",
            &[&"Checkout", &"00000000-0000-0000-0000-000000000012"],
        )
        .is_err());
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "legacy schema conversion is intentionally verified as one ordered scenario"
)]
fn migrations_convert_legacy_system_references_to_native_uuids_and_json_projections() {
    let mut db = test_database();
    for migration in [
        include_str!("../../../migrations/V1__initial_schema.sql"),
        include_str!("../../../migrations/V2__systems.sql"),
        include_str!("../../../migrations/V3__system_workspace.sql"),
        include_str!("../../../migrations/V4__system_environment_relations.sql"),
        include_str!("../../../migrations/V5__system_workspace_name_unique.sql"),
    ] {
        db.batch_execute(migration)
            .expect("legacy schema migration");
    }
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
        "INSERT INTO schedules (id, flow_id, data, next_run_at, created_at) VALUES ($1, $2, $3, $4, $5)",
        &[
            &"schedule-1",
            &"flow-1",
            &r#"{"id":"schedule-1","system_id":"sys_checkout"}"#,
            &"2026-01-02T00:00:00Z",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("legacy schedule");
    db.execute(
        "INSERT INTO settings (key, data) VALUES ($1, $2)",
        &[
            &"environment_settings",
            &r#"{"environments":{"checkout-staging":{"system_id":"sys_checkout","initial_prompt":"Run checkout staging."}}}"#,
        ],
    )
    .expect("legacy environment projection");

    db.batch_execute(include_str!(
        "../../../migrations/V6__systems_native_uuid.sql"
    ))
    .expect("V6 system UUID migration");

    assert_eq!(scalar_string(&mut db, "SELECT data_type FROM information_schema.columns WHERE table_name = 'systems' AND column_name = 'id'"), "uuid");
    assert_eq!(scalar_string(&mut db, "SELECT data_type FROM information_schema.columns WHERE table_name = 'environments' AND column_name = 'system_id'"), "uuid");
    assert_eq!(scalar_string(&mut db, "SELECT data_type FROM information_schema.columns WHERE table_name = 'system_members' AND column_name = 'system_id'"), "uuid");
    let system_id = scalar_string(
        &mut db,
        "SELECT id::text FROM systems WHERE name = 'Checkout'",
    );
    assert_eq!(system_id.len(), 36);
    assert_eq!(
        scalar_string(
            &mut db,
            "SELECT system_id::text FROM environments WHERE id = 'checkout-staging'"
        ),
        system_id
    );
    assert_eq!(
        scalar_string(
            &mut db,
            "SELECT system_id::text FROM system_members WHERE user_id = 'owner'"
        ),
        system_id
    );
    assert_eq!(
        scalar_string(
            &mut db,
            "SELECT data::jsonb ->> 'system_id' FROM flows WHERE id = 'flow-1'"
        ),
        system_id
    );
    assert_eq!(
        scalar_string(
            &mut db,
            "SELECT data::jsonb ->> 'system_id' FROM schedules WHERE id = 'schedule-1'"
        ),
        system_id
    );
    assert_eq!(scalar_string(&mut db, "SELECT data::jsonb #>> '{environments,checkout-staging,system_id}' FROM settings WHERE key = 'environment_settings'"), system_id);
}

fn scalar_i64(db: &mut Client, query: &str) -> i64 {
    db.query_one(query, &[])
        .expect("scalar query")
        .try_get(0)
        .expect("scalar result")
}

fn scalar_string(db: &mut Client, query: &str) -> String {
    db.query_one(query, &[])
        .expect("scalar query")
        .try_get(0)
        .expect("scalar result")
}
