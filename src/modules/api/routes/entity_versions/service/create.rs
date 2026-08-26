use serde_json::Value;

use super::types::{EntityVersion, VersionedEntityType};
use crate::modules::api::service::{
    load_entity_versions, now_iso, save_entity_version, ApiError, AppState, Uuid,
};

/// Allocates and persists one immutable version after entity authorization.
pub(super) fn create_version(
    state: &AppState,
    entity_type: VersionedEntityType,
    entity_id: &str,
    data: Value,
) -> Result<EntityVersion, ApiError> {
    state.with_db(|db| {
        let versions = load_entity_versions(db, entity_type, entity_id)?;
        if let Some(existing) = versions.last().filter(|existing| existing.data == data) {
            return Ok(existing.clone());
        }
        let version = versions
            .last()
            .map_or(1, |previous| previous.version.saturating_add(1));
        let entity_version = EntityVersion {
            id: Uuid::new_v4().to_string(),
            entity_type,
            entity_id: entity_id.to_string(),
            version,
            data,
            created_at: now_iso(),
        };
        save_entity_version(db, &entity_version)?;
        Ok(entity_version)
    })
}
