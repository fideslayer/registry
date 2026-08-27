/// Request body for creating a validation/run set.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct CreateValidationRequest {
    /// Product change context under review.
    #[schema(value_type = Object)]
    pub(crate) change_context: Value,
    /// Selected system-scoped Environment identity.
    pub(crate) environment: EnvironmentRef,
    /// Flow ids to run/review as one validation.
    pub(crate) flow_ids: Vec<String>,
    /// Optional run ids already started for this validation.
    #[serde(default)]
    pub(crate) run_ids: Vec<String>,
}

/// Request body for the unified manual run trigger endpoint.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct StartValidationRunsRequest {
    /// Product change context under review.
    #[serde(default)]
    #[schema(value_type = Object)]
    pub(crate) change_context: Value,
    /// Selected system-scoped Environment identity shared by every Flow Run.
    pub(crate) environment: EnvironmentRef,
    /// Flow ids to trigger as one validation/run set.
    pub(crate) flow_ids: Vec<String>,
}

/// Transitional compatibility alias for older Release Check callers.
#[expect(
    dead_code,
    reason = "legacy wire clients may still use Release Check names"
)]
pub(crate) type ReleaseCheck = Validation;
/// Transitional compatibility alias for older Release Check callers.
#[expect(
    dead_code,
    reason = "legacy wire clients may still use Release Check names"
)]
pub(crate) type ReleaseCheckStatus = ValidationStatus;
/// Transitional compatibility alias for older Release Check callers.
#[expect(
    dead_code,
    reason = "legacy wire clients may still use Release Check names"
)]
pub(crate) type ReleaseCheckSynthesis = ValidationSynthesis;
/// Transitional compatibility request alias for older Release Check callers.
#[expect(
    dead_code,
    reason = "legacy wire clients may still use Release Check names"
)]
pub(crate) type CreateReleaseCheckRequest = CreateValidationRequest;
/// Transitional compatibility request alias for older Release Check callers.
#[expect(
    dead_code,
    reason = "legacy wire clients may still use Release Check names"
)]
pub(crate) type StartReleaseCheckRunsRequest = StartValidationRunsRequest;

/// Response body returned after triggering a grouped manual run.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct StartValidationRunsResponse {
    /// Canonical parent Validation record.
    pub(crate) validation: Validation,
    /// Transitional compatibility alias for older Release Check clients.
    pub(crate) release_check: Validation,
    /// Flow Run records created by this trigger.
    pub(crate) runs: Vec<super::Run>,
    /// Flow definitions selected for this grouped run.
    pub(crate) flows: Vec<super::Flow>,
}

#[cfg(test)]
#[path = "../validations.types_tests.rs"]
mod tests;
