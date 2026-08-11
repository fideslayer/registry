use chrono::Utc;
use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::{
    query::{execute, query_map, query_optional},
    service::{flows_route_service::access_policy::SystemAction, ApiError},
};

use super::SystemMember;

const SYSTEM_MEMBERS: &str = "system_members";

/// Saves or replaces one System membership row.
pub(crate) fn save_system_member(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    let existing_created_at = query_optional(
        db,
        Query::select()
            .column(Alias::new("created_at"))
            .from(Alias::new(SYSTEM_MEMBERS))
            .and_where(
                Expr::col(Alias::new("system_id"))
                    .eq(member.system_id.as_str())
                    .and(Expr::col(Alias::new("user_id")).eq(member.user_id.as_str())),
            )
            .to_owned(),
        |row| row.try_get::<_, String>(0),
    )?;
    let created_at = existing_created_at.unwrap_or_else(|| {
        Utc::now()
            .naive_utc()
            .format("%Y-%m-%d %H:%M:%S")
            .to_string()
    });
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
                member.system_id.clone().into(),
                member.user_id.clone().into(),
                serde_json::to_string(&member.role)?.into(),
                created_at.into(),
            ])
            .on_conflict(
                OnConflict::columns([Alias::new("system_id"), Alias::new("user_id")])
                    .update_columns([Alias::new("role")])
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
    query_map(
        db,
        Query::select()
            .columns([
                Alias::new("system_id"),
                Alias::new("user_id"),
                Alias::new("role"),
            ])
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

/// Deletes one System membership row.
pub(crate) fn delete_system_member(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
) -> Result<(), ApiError> {
    execute(
        db,
        Query::delete()
            .from_table(Alias::new(SYSTEM_MEMBERS))
            .and_where(
                Expr::col(Alias::new("system_id"))
                    .eq(system_id)
                    .and(Expr::col(Alias::new("user_id")).eq(user_id)),
            )
            .to_owned(),
    )?;
    Ok(())
}

/// Counts members for a System.
pub(crate) fn count_system_members(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    query_optional(
        db,
        Query::select()
            .expr(Expr::col(Alias::new("user_id")).count())
            .from(Alias::new(SYSTEM_MEMBERS))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .to_owned(),
        |row| row.try_get::<_, i64>(0),
    )?
    .map(u64::try_from)
    .transpose()
    .map_err(|_error| ApiError::Configuration("member count was negative".to_string()))?
    .ok_or_else(|| ApiError::Configuration("member count query returned no row".to_string()))
}

/// Authorizes one user for a System action from persisted membership state.
pub(crate) fn authorize_system_member(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let role_json = query_optional(
        db,
        Query::select()
            .column(Alias::new("role"))
            .from(Alias::new(SYSTEM_MEMBERS))
            .and_where(
                Expr::col(Alias::new("system_id"))
                    .eq(system_id)
                    .and(Expr::col(Alias::new("user_id")).eq(user_id)),
            )
            .to_owned(),
        |row| row.try_get::<_, String>(0),
    )?;
    let Some(role_json) = role_json else {
        return Ok(false);
    };
    let role = serde_json::from_str::<super::SystemMemberRole>(&role_json)?;
    Ok(role.allows(action))
}
