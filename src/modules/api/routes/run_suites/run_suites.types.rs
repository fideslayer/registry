#[path = "run_suites.types.records.rs"]
/// Contains persisted Run Suite record contracts.
mod records;
#[path = "run_suites.types.requests.rs"]
/// Contains Run Suite request decoding contracts.
mod requests;
#[path = "run_suites.types.synthesis.rs"]
/// Contains Run Suite report synthesis contracts.
mod synthesis;
#[path = "run_suites.types.start_response.rs"]
/// Contains the grouped Run Suite start response contract.
mod start_response;

pub(crate) use records::{RunSuite, RunSuiteStatus};
pub(crate) use requests::{CreateRunSuiteRequest, StartRunSuiteRequest};
pub(crate) use start_response::StartRunSuiteResponse;
pub(crate) use synthesis::{EvidenceRequirementRow, EvidenceRequirementStatus, RunSuiteSynthesis};

#[cfg(test)]
#[path = "run_suites.types_tests.rs"]
mod tests;
