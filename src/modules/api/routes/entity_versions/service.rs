#[path = "service/create.rs"]
/// Creates immutable entity versions.
mod create;
#[path = "flow/service.rs"]
/// Implements Flow entity-version storage.
mod flow;
#[path = "report/service.rs"]
/// Implements Report entity-version storage.
mod report;
#[path = "service/types.rs"]
/// Defines entity-version service types.
mod types;

pub(crate) use flow::{create_flow_version, list_flow_versions};
pub(crate) use report::{create_report_version, list_report_versions};
pub(crate) use types::{EntityVersion, VersionedEntityType};

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
