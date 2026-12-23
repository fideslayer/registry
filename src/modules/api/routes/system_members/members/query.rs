use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, Order, Query};

use crate::modules::api::{
    query::query_map,
    service::ApiError,
};

use super::{storage::parsed_system_id, SystemMember};

/// Loads members with presentation-ready System identifiers in deterministic order.
pub(super) fn load_system_members_in_worker(
    db: &mut Client,
    system_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    query_map(
        db,
        Query::select()
            .expr(system_id_as_text())
            .columns([Alias::new("user_id"), Alias::new("role")])
            .from(Alias::new("system_members"))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .order_by(Alias::new("created_at"), Order::Asc)
            .order_by(Alias::new("user_id"), Order::Asc)
            .to_owned(),
        |row| Ok((row.try_get(0)?, row.try_get(1)?, row.try_get::<_, String>(2)?)),
    )?
    .into_iter()
    .map(|(system_id, user_id, role)| {
        Ok(SystemMember {
            system_id,
            user_id,
            role: serde_json::from_str(&role).map_err(ApiError::StoredData)?,
        })
    })
    .collect()
}

/// Projects a persisted System identifier as text for API output.
fn system_id_as_text() -> sea_query::SimpleExpr {
    Expr::col(Alias::new("system_id")).cast_as(Alias::new("text"))
}
