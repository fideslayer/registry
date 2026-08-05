#![allow(
    clippy::needless_pass_by_value,
    reason = "query-builder statements are owned until they are bound to SQLite"
)]

use rusqlite::{Connection, OptionalExtension, Row};
use sea_query::backend::SqliteQueryBuilder;
use sea_query_rusqlite::RusqliteBinder;

use crate::modules::api::service::ApiError;

/// Executes a query-builder statement and maps every returned row.
pub(crate) fn query_map<T, Q, F>(db: &Connection, statement: Q, map: F) -> Result<Vec<T>, ApiError>
where
    Q: RusqliteBinder,
    F: FnMut(&Row<'_>) -> rusqlite::Result<T>,
{
    let (sql, values) = statement.build_rusqlite(SqliteQueryBuilder);
    let params = values.as_params();
    let mut prepared = db.prepare(&sql)?;
    let rows = prepared.query_map(params.as_slice(), map)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(ApiError::from)
}

/// Executes a query-builder statement and returns its first row, if present.
pub(crate) fn query_optional<T, Q, F>(
    db: &Connection,
    statement: Q,
    map: F,
) -> Result<Option<T>, ApiError>
where
    Q: RusqliteBinder,
    F: FnOnce(&Row<'_>) -> rusqlite::Result<T>,
{
    let (sql, values) = statement.build_rusqlite(SqliteQueryBuilder);
    let params = values.as_params();
    let mut prepared = db.prepare(&sql)?;
    prepared
        .query_row(params.as_slice(), map)
        .optional()
        .map_err(ApiError::from)
}

/// Executes a query-builder mutation statement.
pub(crate) fn execute<Q>(db: &Connection, statement: Q) -> Result<usize, ApiError>
where
    Q: RusqliteBinder,
{
    let (sql, values) = statement.build_rusqlite(SqliteQueryBuilder);
    let params = values.as_params();
    db.execute(&sql, params.as_slice()).map_err(ApiError::from)
}
