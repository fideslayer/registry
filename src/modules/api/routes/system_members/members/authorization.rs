use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::{
    query::query_optional,
    service::{flows_route_service::access_policy::SystemAction, ApiError},
};

use super::storage::parsed_system_id;

/// Evaluates a persisted member role against one requested System action.
pub(super) fn authorize_system_member_in_worker(db: &mut Client, system_id: &str, user_id: &str, action: SystemAction) -> Result<bool, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    let role_json = query_optional(
        db,
        Query::select()
            .column(Alias::new("role"))
            .from(Alias::new("system_members"))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .and_where(Expr::col(Alias::new("user_id")).eq(user_id))
            .to_owned(),
        |row| row.try_get::<_, String>(0),
    )?;
    let Some(role_json) = role_json else {
        return Ok(false);
    };
    let role = serde_json::from_str::<super::SystemMemberRole>(&role_json)?;
    Ok(role.allows(action))
}
