/// Performs the `environment_blocker` internal operation.
fn environment_blocker(
    key: &str,
    proposed_system: &str,
    current_system: Option<&str>,
) -> WorkspaceImportPlanBlocker {
    let current_system = current_system.unwrap_or("another System");
    WorkspaceImportPlanBlocker {
        code: "environment_ownership_conflict".to_string(),
        message: format!(
            "Environment '{key}' belongs to '{current_system}', not '{proposed_system}'"
        ),
        resource_type: "environment".to_string(),
        resource_key: key.to_string(),
    }
}

/// Performs the `plan_fingerprint` internal operation.
fn plan_fingerprint(plan: &WorkspaceImportPlan) -> Result<String, ApiError> {
    let encoded = serde_json::to_vec(plan)?;
    Ok(hex::encode(Sha256::digest(encoded)))
}
