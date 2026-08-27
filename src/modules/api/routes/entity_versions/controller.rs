#[path = "flow/controller.rs"]
/// Handles Flow entity-version actions.
pub(crate) mod flow_controller;
#[path = "report/controller.rs"]
/// Handles Report entity-version actions.
pub(crate) mod report_controller;

pub(crate) use flow_controller::{create_flow_version, list_flow_versions};
pub(crate) use report_controller::{create_report_version, list_report_versions};
