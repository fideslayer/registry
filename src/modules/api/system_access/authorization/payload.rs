use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Builds the Auth Service payload for a system action.
pub(super) fn system_action(
    system_id: &str,
    workspace_id: &str,
    action: SystemAction,
) -> serde_json::Value {
    serde_json::json!({
        "action": action_name(action),
        "resource": {
            "resource_type": "system",
            "resource_id": system_id,
            "workspace_id": workspace_id,
        },
        "context": {"mfa_required": false},
    })
}

/// Maps a Registry action to its Auth Service permission name.
pub(super) const fn action_name(action: SystemAction) -> &'static str {
    match action {
        SystemAction::ViewSystem | SystemAction::ViewReport => "view",
        SystemAction::EditSystem
        | SystemAction::ManageEnvironments
        | SystemAction::CreateFlow
        | SystemAction::EditFlow
        | SystemAction::ManageReports
        | SystemAction::TriggerRun => "edit",
        SystemAction::ManageAccess => "manage_access",
        SystemAction::DeleteSystem => "delete",
    }
}
