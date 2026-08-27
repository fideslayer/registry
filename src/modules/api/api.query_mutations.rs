#![allow(
    clippy::needless_pass_by_value,
    reason = "query-builder statements are owned until they are bound to PostgreSQL"
)]

use postgres::Client as Connection;
use sea_query::backend::PostgresQueryBuilder;
use sea_query_postgres::PostgresBinder;

use crate::modules::api::service::ApiError;

/// Executes a query-builder mutation statement.
pub(crate) fn execute<Q>(db: &mut Connection, statement: Q) -> Result<u64, ApiError>
where
    Q: PostgresBinder,
{
    let (sql, values) = statement.build_postgres(PostgresQueryBuilder);
    db.execute(&sql, &values.as_params())
        .map_err(ApiError::from)
}
