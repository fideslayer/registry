use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Entity kinds that support explicit immutable Registry versions.
pub(crate) enum VersionedEntityType {
    /// A Flow definition.
    Flow,
    /// A Report template.
    Report,
}

#[derive(Debug, Clone, Deserialize, Serialize, utoipa::ToSchema)]
/// An immutable snapshot created explicitly from a current Registry entity.
pub(crate) struct EntityVersion {
    /// Server-generated immutable version identifier.
    pub(crate) id: String,
    /// Kind of Registry entity captured by this version.
    pub(crate) entity_type: VersionedEntityType,
    /// Identifier of the current entity captured by this version.
    pub(crate) entity_id: String,
    /// Monotonically increasing sequence for this entity's explicit versions.
    pub(crate) version: i32,
    /// Exact current entity representation when the version action was requested.
    #[schema(value_type = Object)]
    pub(crate) data: Value,
    /// Timestamp when Registry persisted this immutable version.
    pub(crate) created_at: String,
}
