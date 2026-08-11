#![allow(
    clippy::needless_pass_by_value,
    reason = "query-builder statements are owned until they are bound to PostgreSQL"
)]

use postgres::{Client as Connection, Row};
use sea_query::backend::PostgresQueryBuilder;
use sea_query_postgres::PostgresBinder;

use crate::modules::api::service::ApiError;

/// Executes a query-builder statement and maps every returned row.
pub(crate) fn query_map<T, Q, F>(
    db: &mut Connection,
    statement: Q,
    map: F,
) -> Result<Vec<T>, ApiError>
where
    Q: PostgresBinder,
    F: FnMut(&Row) -> Result<T, postgres::Error>,
{
    let (sql, values) = statement.build_postgres(PostgresQueryBuilder);
    tokio::task::block_in_place(|| {
        db.query(&sql, &values.as_params())?
            .iter()
            .map(map)
            .collect::<Result<Vec<_>, _>>()
            .map_err(ApiError::from)
    })
}

/// Executes a query-builder statement and returns its first row, if present.
pub(crate) fn query_optional<T, Q, F>(
    db: &mut Connection,
    statement: Q,
    map: F,
) -> Result<Option<T>, ApiError>
where
    Q: PostgresBinder,
    F: FnOnce(&Row) -> Result<T, postgres::Error>,
{
    let (sql, values) = statement.build_postgres(PostgresQueryBuilder);
    tokio::task::block_in_place(|| {
        db.query_opt(&sql, &values.as_params())?
            .map(|row| map(&row))
            .transpose()
            .map_err(ApiError::from)
    })
}

/// Executes a query-builder mutation statement.
pub(crate) fn execute<Q>(db: &mut Connection, statement: Q) -> Result<u64, ApiError>
where
    Q: PostgresBinder,
{
    let (sql, values) = statement.build_postgres(PostgresQueryBuilder);
    tokio::task::block_in_place(|| {
        db.execute(&sql, &values.as_params())
            .map_err(ApiError::from)
    })
}
