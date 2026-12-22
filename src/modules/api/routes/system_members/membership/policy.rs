use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, ApiError,
};

use super::{authorize_system_member, SystemMemberRole};

/// Validates that an empty System membership set starts with the acting owner.
pub(crate) fn validate_initial_owner(
    principal_user_id: &str,
    member_user_id: &str,
    role: &SystemMemberRole,
) -> Result<(), ApiError> {
    if principal_user_id == member_user_id && *role == SystemMemberRole::Owner {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

/// Returns whether a member removal would remove the final owner.
pub(crate) fn is_final_owner_removal(
    principal_user_id: &str,
    member_user_id: &str,
    member_count: u64,
) -> bool {
    principal_user_id == member_user_id && member_count == 1
}

/// Requires a persisted member to have the requested System action.
pub(super) fn require_member_action(
    db: &mut postgres::Client,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    authorize_system_member(db, system_id, user_id, action)?.then_some(()).ok_or(ApiError::Forbidden)
}
