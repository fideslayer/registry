use postgres::Client;

use crate::modules::api::{
    service::{flows_route_service::access_policy::SystemAction, normalized_system_id, run_db, ApiError},
};

use super::SystemMember;

/// Saves or replaces one System membership row.
pub(crate) fn save_system_member(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    run_db(|| super::member_mutations::save_system_member_in_worker(db, member))
}

/// Loads all members for one System, ordered for deterministic API output.
pub(crate) fn load_system_members(db: &mut Client, system_id: &str) -> Result<Vec<SystemMember>, ApiError> {
    run_db(|| super::member_query::load_system_members_in_worker(db, system_id))
}

/// Deletes one System membership row.
pub(crate) fn delete_system_member(db: &mut Client, system_id: &str, user_id: &str) -> Result<(), ApiError> {
    run_db(|| super::member_mutations::delete_system_member_in_worker(db, system_id, user_id))
}

/// Counts members for a System.
pub(crate) fn count_system_members(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    run_db(|| super::member_counts::count_system_members_in_worker(db, system_id))
}

/// Authorizes one user for a System action from persisted membership state.
pub(crate) fn authorize_system_member(db: &mut Client, system_id: &str, user_id: &str, action: SystemAction) -> Result<bool, ApiError> {
    run_db(|| super::member_authorization::authorize_system_member_in_worker(db, system_id, user_id, action))
}

/// Parses a normalized System identifier for persistence queries.
pub(super) fn parsed_system_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(&normalized_system_id(value)?)
        .map_err(|_error| ApiError::BadRequest("system_id must be a UUID".to_string()))
}
