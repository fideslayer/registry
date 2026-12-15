use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

/// Builds the Auth Service path for a Workspace invitation collection or invitation.
pub(super) fn invitation_path(workspace_id: &str, invitation_id: Option<&str>) -> String {
    let workspace_id = utf8_percent_encode(workspace_id, NON_ALPHANUMERIC);
    invitation_id.map_or_else(
        || format!("/v1/workspaces/{workspace_id}/invitations"),
        |invitation_id| {
            format!(
                "/v1/workspaces/{workspace_id}/invitations/{}",
                utf8_percent_encode(invitation_id, NON_ALPHANUMERIC),
            )
        },
    )
}
