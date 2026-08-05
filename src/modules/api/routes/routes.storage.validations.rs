use sea_query::{Alias, OnConflict, Query};

use crate::modules::api::{
    query::{execute, query_map},
    service::{ApiError, Validation},
};

const VALIDATIONS: &str = "validations";
const RELEASE_CHECKS: &str = "release_checks";

fn json_insert<Q>(db: &rusqlite::Connection, statement: Q) -> Result<(), ApiError>
where
    Q: sea_query_rusqlite::RusqliteBinder,
{
    execute(db, statement)?;
    Ok(())
}

struct ValidationRow {
    id: String,
    data: String,
    created_at: String,
}

/// Loads validations and legacy release checks in one deterministic result.
pub(crate) fn load_validations(db: &rusqlite::Connection) -> Result<Vec<Validation>, ApiError> {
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
                id: row.get(0)?,
                data: row.get(1)?,
                created_at: row.get(2)?,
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
                id: row.get(0)?,
                data: row.get(1)?,
                created_at: row.get(2)?,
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

/// Saves a validation in both current and legacy storage tables.
pub(crate) fn save_validation(
    db: &rusqlite::Connection,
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
