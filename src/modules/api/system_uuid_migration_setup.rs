use postgres::Client;

use super::{
    system_uuid_legacy_records_setup::insert_legacy_system_records,
    system_uuid_legacy_schema_setup::apply_legacy_system_schema, test_database,
};

/// Creates migrated legacy system records for UUID migration contract assertions.
pub(super) fn migrated_legacy_system_database() -> Client {
    let mut db = test_database();
    apply_legacy_system_schema(&mut db);
    insert_legacy_system_records(&mut db);
    db.batch_execute(include_str!(
        "../../../migrations/V6__systems_native_uuid.sql"
    ))
    .expect("V6 system UUID migration");
    db
}
