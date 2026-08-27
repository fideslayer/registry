use chrono::Utc;
use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::{
        flows_route_service::access_policy::SystemAction, normalized_system_id, run_db, ApiError,
    },
};

use super::SystemMember;

/// Defines the `SYSTEM_MEMBERS` internal constant.
const SYSTEM_MEMBERS: &str = "system_members";

/// Saves or replaces one System membership row.
pub(crate) fn save_system_member(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    run_db(|| save_system_member_in_worker(db, member))
}

/// Performs the `save_system_member_in_worker` internal operation.
fn save_system_member_in_worker(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    let system_id = parsed_system_id(&member.system_id)?;
    execute(
        db,
        Query::insert()
            .into_table(Alias::new(SYSTEM_MEMBERS))
            .columns([
                Alias::new("system_id"),
                Alias::new("user_id"),
                Alias::new("role"),
                Alias::new("created_at"),
            ])
            .values_panic([
                system_id.into(),
                member.user_id.clone().into(),
                serde_json::to_string(&member.role)?.into(),
                Utc::now().to_rfc3339().into(),
            ])
            .on_conflict(
                OnConflict::columns([Alias::new("system_id"), Alias::new("user_id")])
                    .update_column(Alias::new("role"))
                    .to_owned(),
            )
            .to_owned(),
    )?;
    Ok(())
}

/// Loads all members for one System, ordered for deterministic API output.
pub(crate) fn load_system_members(
    db: &mut Client,
    system_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    run_db(|| load_system_members_in_worker(db, system_id))
}

/// Performs the `load_system_members_in_worker` internal operation.
fn load_system_members_in_worker(
    db: &mut Client,
    system_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    query_map(
        db,
        Query::select()
            .expr(system_id_as_text())
            .columns([Alias::new("user_id"), Alias::new("role")])
            .from(Alias::new(SYSTEM_MEMBERS))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .order_by(Alias::new("created_at"), Order::Asc)
            .order_by(Alias::new("user_id"), Order::Asc)
            .to_owned(),
        |row| {
            Ok((
                row.try_get(0)?,
                row.try_get(1)?,
                row.try_get::<_, String>(2)?,
            ))
        },
    )?
    .into_iter()
    .map(|(system_id, user_id, role)| {
        Ok(SystemMember {
            system_id,
            user_id,
            role: serde_json::from_str(&role)?,
        })
    })
    .collect()
}
