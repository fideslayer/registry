use postgres::Client;

use super::scalar_string;

/// Verifies JSON projections preserve the migrated native System UUID.
pub(super) fn assert_system_reference_projections(db: &mut Client, system_id: &str) {
    assert_eq!(
        scalar_string(
            db,
            "SELECT system_id::text FROM environments WHERE id = 'checkout-staging'",
        ),
        system_id
    );
    assert_eq!(
        scalar_string(
            db,
            "SELECT system_id::text FROM system_members WHERE user_id = 'owner'",
        ),
        system_id
    );
    assert_eq!(
        scalar_string(
            db,
            "SELECT data::jsonb ->> 'system_id' FROM flows WHERE id = 'flow-1'",
        ),
        system_id
    );
    assert_eq!(
        scalar_string(
            db,
            "SELECT data::jsonb #>> '{environments,checkout-staging,system_id}' FROM settings WHERE key = 'environment_settings'",
        ),
        system_id
    );
}
