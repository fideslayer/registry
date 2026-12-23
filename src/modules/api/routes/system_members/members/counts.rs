use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::{query::query_optional, service::ApiError};

use super::storage::parsed_system_id;

/// Counts persisted System members in the database worker.
pub(super) fn count_system_members_in_worker(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    let count: i64 = query_optional(
        db,
        Query::select()
            .expr(Expr::col(Alias::new("user_id")).count())
            .from(Alias::new("system_members"))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .to_owned(),
        |row| row.try_get(0),
    )?
    .unwrap_or_default();
    u64::try_from(count).map_err(|_error| ApiError::Configuration("member count was negative".to_string()))
}
