use super::{scalar_string, system_uuid_migration_setup::migrated_legacy_system_database};

/// Verifies UUID migration preserves legacy system relationships and JSON projections.
#[test]
fn migrations_convert_legacy_system_references_to_native_uuids_and_json_projections() {
    let mut db = migrated_legacy_system_database();
    for (table, column) in [
        ("systems", "id"),
        ("environments", "system_id"),
        ("system_members", "system_id"),
    ] {
        assert_eq!(
            scalar_string(&mut db, &format!(
                "SELECT data_type FROM information_schema.columns WHERE table_name = '{table}' AND column_name = '{column}'"
            )),
            "uuid"
        );
    }
    let system_id = scalar_string(
        &mut db,
        "SELECT id::text FROM systems WHERE name = 'Checkout'",
    );
    assert_eq!(system_id.len(), 36);
    for query in [
        "SELECT system_id::text FROM environments WHERE id = 'checkout-staging'",
        "SELECT system_id::text FROM system_members WHERE user_id = 'owner'",
        "SELECT data::jsonb ->> 'system_id' FROM flows WHERE id = 'flow-1'",
        "SELECT data::jsonb #>> '{environments,checkout-staging,system_id}' FROM settings WHERE key = 'environment_settings'",
    ] {
        assert_eq!(scalar_string(&mut db, query), system_id);
    }
}
