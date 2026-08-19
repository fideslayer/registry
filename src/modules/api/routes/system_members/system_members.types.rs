use serde::{Deserialize, Serialize};

use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Role assigned to one user on one System.
pub(crate) enum SystemMemberRole {
    /// Represents the `Owner` case.
    Owner,
    /// Represents the `Manager` case.
    Manager,
    /// Represents the `Viewer` case.
    Viewer,
}

impl SystemMemberRole {
    /// Returns true when this role allows the protected System action.
    pub(crate) const fn allows(&self, action: SystemAction) -> bool {
        match self {
            Self::Owner => true,
            Self::Manager => matches!(
                action,
                SystemAction::ViewSystem
                    | SystemAction::EditSystem
                    | SystemAction::ManageEnvironments
                    | SystemAction::CreateFlow
                    | SystemAction::EditFlow
                    | SystemAction::TriggerRun
                    | SystemAction::ViewReport
                    | SystemAction::DeleteSystem
            ),
            Self::Viewer => matches!(action, SystemAction::ViewSystem | SystemAction::ViewReport),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
/// Persistent membership row connecting a user to a shared System.
pub(crate) struct SystemMember {
    /// Stable System identifier.
    pub(crate) system_id: String,
    /// Stable user/principal identifier.
    pub(crate) user_id: String,
    /// System-scoped role for this user.
    pub(crate) role: SystemMemberRole,
}
