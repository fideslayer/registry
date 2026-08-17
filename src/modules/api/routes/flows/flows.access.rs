use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::SystemEnvironment;

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
/// Attribute-based allow policy for one System resource.
pub struct SystemAccessPolicy {
    /// Workspace boundary the System belongs to.
    pub(crate) workspace_id: String,
    /// Positive allow grants keyed by protected action.
    pub(crate) grants: BTreeMap<SystemAction, Vec<SystemAccessGrant>>,
}

impl SystemAccessPolicy {
    pub(crate) fn default_for_workspace(workspace_id: &str) -> Self {
        let mut grants = BTreeMap::new();
        grants.insert(
            SystemAction::ViewSystem,
            role_grants(["admin", "editor", "runner", "viewer"]),
        );
        grants.insert(SystemAction::EditSystem, role_grants(["admin", "editor"]));
        grants.insert(
            SystemAction::ManageEnvironments,
            role_grants(["admin", "editor"]),
        );
        grants.insert(SystemAction::CreateFlow, role_grants(["admin", "editor"]));
        grants.insert(SystemAction::EditFlow, role_grants(["admin", "editor"]));
        grants.insert(
            SystemAction::ManageReports,
            role_grants(["admin", "editor"]),
        );
        grants.insert(
            SystemAction::TriggerRun,
            role_grants(["admin", "editor", "runner"]),
        );
        grants.insert(
            SystemAction::ViewReport,
            role_grants(["admin", "editor", "runner", "viewer"]),
        );
        grants.insert(SystemAction::ManageAccess, role_grants(["admin"]));
        Self {
            workspace_id: workspace_id.to_string(),
            grants,
        }
    }
}

#[derive(
    Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
/// Protected action that must be allowed for a System-scoped resource.
pub enum SystemAction {
    ViewSystem,
    EditSystem,
    ManageEnvironments,
    CreateFlow,
    EditFlow,
    ManageReports,
    TriggerRun,
    ViewReport,
    ManageAccess,
    DeleteSystem,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
/// One attribute-based access grant. All required attributes must match the principal.
pub struct SystemAccessGrant {
    pub(crate) required: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
/// Authenticated principal attributes used for System authorization decisions.
pub struct SystemPrincipal {
    pub(crate) user_id: String,
    pub(crate) workspace_id: String,
    pub(crate) attributes: BTreeMap<String, String>,
}

impl SystemPrincipal {
    pub(crate) fn new<const N: usize>(
        user_id: &str,
        workspace_id: &str,
        attributes: [(&str, &str); N],
    ) -> Self {
        Self {
            user_id: user_id.to_string(),
            workspace_id: workspace_id.to_string(),
            attributes: attributes
                .into_iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
        }
    }
}

pub(crate) fn can_access_system(
    environment: &SystemEnvironment,
    action: SystemAction,
    principal: &SystemPrincipal,
) -> bool {
    let Some(policy) = environment.access_policy.as_ref() else {
        return false;
    };
    if policy.workspace_id != principal.workspace_id {
        return false;
    }
    policy
        .grants
        .get(&action)
        .is_some_and(|grants| grants.iter().any(|grant| grant.matches(principal)))
}

impl SystemAccessGrant {
    fn matches(&self, principal: &SystemPrincipal) -> bool {
        !self.required.is_empty()
            && self
                .required
                .iter()
                .all(|(key, value)| principal.attributes.get(key) == Some(value))
    }
}

fn role_grants<const N: usize>(roles: [&str; N]) -> Vec<SystemAccessGrant> {
    roles
        .into_iter()
        .map(|role| SystemAccessGrant {
            required: BTreeMap::from([("system_role".to_string(), role.to_string())]),
        })
        .collect()
}

#[cfg(test)]
#[path = "flows.access_tests.rs"]
mod tests;
