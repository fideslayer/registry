use sea_query::{Alias, OnConflict, Query};

use crate::modules::api::{
    query::query_map,
    service::{ApiError, Validation},
};

use super::{json_insert, RELEASE_CHECKS, VALIDATIONS};

/// Defines the `ValidationRow` internal type.
struct ValidationRow {
    /// Holds the `id` value.
    id: String,
    /// Holds the `data` value.
    data: String,
    /// Holds the `created_at` value.
    created_at: String,
}

/// Loads validations and legacy release checks in one deterministic result.
pub(crate) fn load_validations(db: &mut postgres::Client) -> Result<Vec<Validation>, ApiError> {
    let mut rows = query_map(
        db,
        Query::select()
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .from(Alias::new(VALIDATIONS))
            .to_owned(),
        |row| {
            Ok(ValidationRow {
                id: row.try_get(0)?,
                data: row.try_get(1)?,
                created_at: row.try_get(2)?,
            })
        },
    )?;
    let legacy_rows = query_map(
        db,
        Query::select()
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .from(Alias::new(RELEASE_CHECKS))
            .to_owned(),
        |row| {
            Ok(ValidationRow {
                id: row.try_get(0)?,
                data: row.try_get(1)?,
                created_at: row.try_get(2)?,
            })
        },
    )?;
    let known_ids = rows
        .iter()
        .map(|row| row.id.clone())
        .collect::<std::collections::HashSet<_>>();
    rows.extend(
        legacy_rows
            .into_iter()
            .filter(|row| !known_ids.contains(&row.id)),
    );
    rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    rows.into_iter()
        .map(|row| serde_json::from_str(&row.data).map_err(ApiError::from))
        .collect()
}
