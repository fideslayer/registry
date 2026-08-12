use sea_query::{Alias, Expr, ExprTrait, OnConflict, Query};

use crate::modules::api::{
    query::query_map,
    service::{ApiError, Validation},
};

use super::{json_insert, RELEASE_CHECKS, VALIDATIONS};

struct ValidationRow {
    id: String,
    data: String,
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

/// Loads one validation from current or legacy storage.
pub(crate) fn load_validation(
    db: &mut postgres::Client,
    id: &str,
) -> Result<Option<Validation>, ApiError> {
    for table in [VALIDATIONS, RELEASE_CHECKS] {
        if let Some(validation) = super::load_optional_json(
            db,
            Query::select()
                .column(Alias::new("data"))
                .from(Alias::new(table))
                .and_where(Expr::col(Alias::new("id")).eq(id))
                .to_owned(),
        )? {
            return Ok(Some(validation));
        }
    }
    Ok(None)
}

/// Saves a validation in both current and legacy storage tables.
pub(crate) fn save_validation(
    db: &mut postgres::Client,
    validation: &Validation,
) -> Result<(), ApiError> {
    let data = serde_json::to_string(validation)?;
    for table in [VALIDATIONS, RELEASE_CHECKS] {
        json_insert(
            db,
            Query::insert()
                .into_table(Alias::new(table))
                .columns([
                    Alias::new("id"),
                    Alias::new("data"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    validation.id.clone().into(),
                    data.clone().into(),
                    validation.created_at.clone().into(),
                ])
                .on_conflict(
                    OnConflict::column(Alias::new("id"))
                        .update_columns([Alias::new("data"), Alias::new("created_at")])
                        .to_owned(),
                )
                .to_owned(),
        )?;
    }
    Ok(())
}

/// Removes one validation from both current and legacy storage tables.
pub(crate) fn delete_validation(db: &mut postgres::Client, id: &str) -> Result<bool, ApiError> {
    let mut deleted = false;
    for table in [VALIDATIONS, RELEASE_CHECKS] {
        deleted |= crate::modules::api::query::execute(
            db,
            Query::delete()
                .from_table(Alias::new(table))
                .and_where(Expr::col(Alias::new("id")).eq(id))
                .to_owned(),
        )? > 0;
    }
    Ok(deleted)
}
