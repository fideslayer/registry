use super::{scalar_string, test_database};

#[test]
fn flow_instructions_migration_replaces_the_retired_skill_key() {
    let mut db = test_database();
    db.batch_execute(include_str!(
        "../../../../migrations/V1__initial_schema.sql"
    ))
    .expect("initial flow storage");
    db.execute(
        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
        &[
            &"flow-1",
            &r#"{"id":"flow-1","skill":"Verify checkout."}"#,
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("legacy flow");

    db.batch_execute(include_str!(
        "../../../../migrations/V16__flow_instructions.sql"
    ))
    .expect("Flow instructions migration");

    assert_eq!(
        scalar_string(
            &mut db,
            "SELECT data::jsonb ->> 'instructions' FROM flows WHERE id = 'flow-1'"
        ),
        "Verify checkout."
    );
    assert!(db
        .query_one(
            "SELECT NOT (data::jsonb ? 'skill') FROM flows WHERE id = 'flow-1'",
            &[],
        )
        .expect("retired field lookup")
        .get::<_, bool>(0));
}
