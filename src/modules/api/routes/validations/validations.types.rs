#[path = "validations.types.legacy.rs"]
/// Contains stable Release Check compatibility aliases.
mod legacy;
#[path = "validations.types.records.rs"]
/// Contains persisted Validation record contracts.
mod records;
#[path = "validations.types.requests.rs"]
/// Contains Validation request decoding contracts.
mod requests;
#[path = "validations.types.synthesis.rs"]
/// Contains Validation report synthesis contracts.
mod synthesis;
#[path = "validations.types.start_response.rs"]
/// Contains the grouped Validation-run response contract.
mod start_response;

#[expect(unused_imports, reason = "legacy aliases preserve the historical validation module contract")]
pub(crate) use legacy::{CreateReleaseCheckRequest, ReleaseCheck, ReleaseCheckStatus, ReleaseCheckSynthesis, StartReleaseCheckRunsRequest};
pub(crate) use records::{Validation, ValidationStatus};
pub(crate) use requests::{CreateValidationRequest, StartValidationRunsRequest};
pub(crate) use start_response::StartValidationRunsResponse;
pub(crate) use synthesis::{EvidenceRequirementRow, EvidenceRequirementStatus, ValidationSynthesis};

#[cfg(test)]
#[path = "validations.types_tests.rs"]
mod tests;
