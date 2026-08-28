use super::{CreateValidationRequest, StartValidationRunsRequest, Validation, ValidationStatus, ValidationSynthesis};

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
