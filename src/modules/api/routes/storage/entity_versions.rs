use sea_query::{Alias, Expr, ExprTrait, Order, Query};

use crate::modules::api::service::{ApiError, EntityVersion, VersionedEntityType};

use super::{json_insert, load_json, ENTITY_VERSIONS};

/// Loads immutable versions for one Registry entity in ascending version order.
pub(crate) fn load_entity_versions(
    db: &mut postgres::Client,
    entity_type: VersionedEntityType,
    entity_id: &str,
) -> Result<Vec<EntityVersion>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(ENTITY_VERSIONS))
            .and_where(Expr::col(Alias::new("entity_type")).eq(entity_type_name(entity_type)))
            .and_where(Expr::col(Alias::new("entity_id")).eq(entity_id))
            .order_by(Alias::new("version"), Order::Asc)
            .to_owned(),
    )
}

/// Saves a new immutable entity version without an upsert path.
pub(crate) fn save_entity_version(
    db: &mut postgres::Client,
    entity_version: &EntityVersion,
) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(ENTITY_VERSIONS))
            .columns([
                Alias::new("id"),
                Alias::new("entity_type"),
                Alias::new("entity_id"),
                Alias::new("version"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .values_panic([
                uuid::Uuid::parse_str(&entity_version.id)
                    .map_err(|_error| {
                        ApiError::BadRequest("version id must be a UUID".to_string())
                    })?
                    .into(),
                entity_type_name(entity_version.entity_type).into(),
                entity_version.entity_id.clone().into(),
                entity_version.version.into(),
                serde_json::to_string(entity_version)?.into(),
                entity_version.created_at.clone().into(),
            ])
            .to_owned(),
    )
}

/// Maps the typed entity kind to its persisted Registry value.
const fn entity_type_name(entity_type: VersionedEntityType) -> &'static str {
    match entity_type {
        VersionedEntityType::Flow => "flow",
        VersionedEntityType::Report => "report",
    }
}
