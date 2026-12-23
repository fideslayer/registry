#[path = "../routes/flows/create/controller.rs"]
/// Provides Flow-creation route behavior.
mod flows_create_controller;
#[path = "../routes/flows/create_request/request.rs"]
/// Provides Flow-creation request decoding behavior.
mod flows_create_request;
#[path = "../routes/flows/create/service.rs"]
/// Provides Flow-creation service behavior.
pub(crate) mod flows_create_service;
#[path = "../routes/flows/get/controller.rs"]
/// Provides Flow-read route behavior.
mod flows_get_controller;
#[path = "../routes/flows/get/service.rs"]
/// Provides Flow-read service behavior.
mod flows_get_service;
#[path = "../routes/flows/list/controller.rs"]
/// Provides Flow-list route behavior.
mod flows_list_controller;
#[path = "../routes/flows/list/service.rs"]
/// Provides Flow-list service behavior.
mod flows_list_service;
#[path = "../routes/flows/mermaid/flowchart.rs"]
/// Provides the shared Mermaid authoring schema.
pub(crate) mod mermaid_flowchart;
#[path = "../routes/reports/reports.validation.rs"]
/// Provides report request validation behavior.
mod reports_validation;
#[path = "../routes/flows/delete/controller.rs"]
/// Provides internal `flows_delete_controller` behavior.
mod flows_delete_controller;
#[path = "../routes/flows/delete/service.rs"]
/// Provides internal `flows_delete_service` behavior.
pub(crate) mod flows_delete_service;
#[path = "../routes/flows/evidence_requirements/store.rs"]
/// Stores the evidence a Flow requires per step.
pub(crate) mod evidence_requirements_store;
#[path = "../routes/flows/evidence_requirements/controller.rs"]
/// Serves the evidence a Flow requires per step.
mod flows_evidence_requirements_controller;
pub(crate) use flows_evidence_requirements_controller::{
    get_flow_evidence_requirements, put_flow_evidence_requirements,
};
