use chrono::Utc;
use postgres::Client;

use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id, run_db, ApiError,
};

use super::SystemMember;

/// Saves or replaces one System membership row.
pub(crate) fn save_system_member(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    run_db(|| save_system_member_in_worker(db, member))
}

fn save_system_member_in_worker(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    let system_id = normalized_system_id(&member.system_id)?;
    let existing_created_at = db
        .query_opt(
            "SELECT created_at FROM system_members WHERE system_id = ($1::text)::uuid AND user_id = $2",
            &[&system_id, &member.user_id],
        )?
        .map(|row| row.try_get(0))
        .transpose()?;
    let created_at = existing_created_at.unwrap_or_else(|| {
        Utc::now()
            .naive_utc()
            .format("%Y-%m-%d %H:%M:%S")
            .to_string()
    });
    db.execute(
        "INSERT INTO system_members (system_id, user_id, role, created_at)
         VALUES (($1::text)::uuid, $2, $3, $4)
         ON CONFLICT (system_id, user_id) DO UPDATE SET role = EXCLUDED.role",
        &[
            &system_id,
            &member.user_id,
            &serde_json::to_string(&member.role)?,
            &created_at,
        ],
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

fn load_system_members_in_worker(
    db: &mut Client,
    system_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    db.query(
        "SELECT system_id::text, user_id, role FROM system_members
         WHERE system_id = ($1::text)::uuid ORDER BY created_at, user_id",
        &[&system_id],
    )?
    .iter()
    .map(|row| {
        Ok(SystemMember {
            system_id: row.try_get(0)?,
            user_id: row.try_get(1)?,
            role: serde_json::from_str(&row.try_get::<_, String>(2)?)?,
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
    run_db(|| delete_system_member_in_worker(db, system_id, user_id))
}

fn delete_system_member_in_worker(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
) -> Result<(), ApiError> {
    let system_id = normalized_system_id(system_id)?;
    db.execute(
        "DELETE FROM system_members WHERE system_id = ($1::text)::uuid AND user_id = $2",
        &[&system_id, &user_id],
    )?;
    Ok(())
}

/// Counts members for a System.
pub(crate) fn count_system_members(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    run_db(|| count_system_members_in_worker(db, system_id))
}

fn count_system_members_in_worker(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let count: i64 = db
        .query_one(
            "SELECT COUNT(user_id) FROM system_members WHERE system_id = ($1::text)::uuid",
            &[&system_id],
        )?
        .try_get(0)?;
    u64::try_from(count)
        .map_err(|_error| ApiError::Configuration("member count was negative".to_string()))
}

/// Authorizes one user for a System action from persisted membership state.
pub(crate) fn authorize_system_member(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    run_db(|| authorize_system_member_in_worker(db, system_id, user_id, action))
}

fn authorize_system_member_in_worker(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let role_json = db
        .query_opt(
            "SELECT role FROM system_members WHERE system_id = ($1::text)::uuid AND user_id = $2",
            &[&system_id, &user_id],
        )?
        .map(|row| row.try_get::<_, String>(0))
        .transpose()?;
    let Some(role_json) = role_json else {
        return Ok(false);
    };
    let role = serde_json::from_str::<super::SystemMemberRole>(&role_json)?;
    Ok(role.allows(action))
}
