use rusqlite::{params, Connection, OptionalExtension};

use crate::modules::api::service::{flows_route_service::access_policy::SystemAction, ApiError};

use super::SystemMember;

/// Saves or replaces one System membership row.
pub(crate) fn save_system_member(db: &Connection, member: &SystemMember) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO system_members (system_id, user_id, role, created_at)
        VALUES (?1, ?2, ?3, COALESCE(
            (SELECT created_at FROM system_members WHERE system_id = ?1 AND user_id = ?2),
            CURRENT_TIMESTAMP
        ))",
        params![
            member.system_id,
            member.user_id,
            serde_json::to_string(&member.role)?
        ],
    )?;
    Ok(())
}

/// Loads all members for one System, ordered for deterministic API output.
pub(crate) fn load_system_members(
    db: &Connection,
    system_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    let mut statement = db.prepare(
        "SELECT system_id, user_id, role FROM system_members
        WHERE system_id = ?1 ORDER BY created_at, user_id",
    )?;
    let rows = statement.query_map([system_id], |row| {
        let role_json: String = row.get(2)?;
        Ok(SystemMember {
            system_id: row.get(0)?,
            user_id: row.get(1)?,
            role: serde_json::from_str(&role_json).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    2,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?,
        })
    })?;
    rows.map(|row| Ok(row?)).collect()
}

/// Deletes one System membership row.
pub(crate) fn delete_system_member(
    db: &Connection,
    system_id: &str,
    user_id: &str,
) -> Result<(), ApiError> {
    db.execute(
        "DELETE FROM system_members WHERE system_id = ?1 AND user_id = ?2",
        params![system_id, user_id],
    )?;
    Ok(())
}

/// Counts members for a System.
pub(crate) fn count_system_members(db: &Connection, system_id: &str) -> Result<u64, ApiError> {
    let count = db.query_row(
        "SELECT COUNT(*) FROM system_members WHERE system_id = ?1",
        [system_id],
        |row| row.get::<_, u64>(0),
    )?;
    Ok(count)
}

/// Authorizes one user for a System action from persisted membership state.
pub(crate) fn authorize_system_member(
    db: &Connection,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let role_json: Option<String> = db
        .query_row(
            "SELECT role FROM system_members WHERE system_id = ?1 AND user_id = ?2",
            params![system_id, user_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(role_json) = role_json else {
        return Ok(false);
    };
    let role = serde_json::from_str::<super::SystemMemberRole>(&role_json)?;
    Ok(role.allows(action))
}
