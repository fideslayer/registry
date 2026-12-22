#[path = "entity_version_openapi_actions.rs"]
mod entity_version_openapi_actions;
use crate::modules::api::routes::openapi::openapi_document;

#[path = "flow_detail_openapi_operations.rs"]
mod flow_detail_openapi_operations;
#[path = "flow_openapi_mermaid_flowchart_contracts.rs"]
mod flow_openapi_mermaid_flowchart_contracts;
#[path = "flow_openapi_request_schema_constraints.rs"]
mod flow_openapi_request_schema_constraints;
#[path = "mcp_openapi_response_contracts.rs"]
mod mcp_openapi_response_contracts;
#[path = "openapi_contracts/absent_request_body.rs"]
mod openapi_absent_request_body_contracts;
mod openapi_contract_tests;
#[path = "openapi_contracts/operation_provenance.rs"]
mod openapi_operation_provenance_contracts;
#[path = "openapi_contracts/optional_request_body.rs"]
mod openapi_optional_request_body_contracts;
#[path = "openapi_contracts/required_request_body.rs"]
mod openapi_required_request_body_contracts;
#[path = "openapi_contracts/response_description.rs"]
mod openapi_response_description_contracts;
#[path = "report_openapi_contracts.rs"]
mod report_openapi_contracts;
#[path = "workspace_membership_openapi_operations.rs"]
mod workspace_membership_openapi_operations;
