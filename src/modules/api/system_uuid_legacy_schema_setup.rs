use postgres::Client;

/// Applies the system schema migrations that preceded native UUID identifiers.
pub(super) fn apply_legacy_system_schema(db: &mut Client) {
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
}
