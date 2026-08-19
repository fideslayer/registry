#[test]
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

    assert_eq!(scalar_string(&mut db, "SELECT data::jsonb #>> '{environments,checkout-staging,system_id}' FROM settings WHERE key = 'environment_settings'"), system_id);
}
