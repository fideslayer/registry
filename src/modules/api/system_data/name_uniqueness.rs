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
