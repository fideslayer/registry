use sha2::{Digest, Sha256};

use super::contracts::{WorkspaceImportPlan, WorkspaceImportPlanBlocker};
use crate::modules::api::service::ApiError;

/// Creates an ownership-conflict blocker for a proposed environment.
pub(super) fn environment_blocker(
    key: &str,
    proposed_system: &str,
    current_system: Option<&str>,
) -> WorkspaceImportPlanBlocker {
    let current_system = current_system.unwrap_or("another System");
    WorkspaceImportPlanBlocker {
        code: "environment_ownership_conflict".to_string(),
        message: format!("Environment '{key}' belongs to '{current_system}', not '{proposed_system}'"),
        resource_type: "environment".to_string(),
        resource_key: key.to_string(),
    }
}

/// Serializes an import plan into its stable SHA-256 fingerprint.
pub(super) fn plan_fingerprint(plan: &WorkspaceImportPlan) -> Result<String, ApiError> {
    Ok(hex::encode(Sha256::digest(serde_json::to_vec(plan)?)))
}