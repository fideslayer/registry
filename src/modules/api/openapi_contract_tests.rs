use crate::modules::api::{
    routes::{
        openapi::{documented_rest_operations, openapi_document},
        router::allowed_request_headers,
    },
    service::parse_cors_allowed_origins_for_test,
};

#[path = "cors_origin_policy_contract_tests.rs"]
mod cors_origin_policy_contract_tests;
#[path = "cors_trace_context_contract_tests.rs"]
mod cors_trace_context_contract_tests;
#[path = "openapi_artifact_consistency_tests.rs"]
mod openapi_artifact_consistency_tests;
#[path = "openapi_flow_composition_documentation_tests.rs"]
mod openapi_flow_composition_documentation_tests;
#[path = "openapi_flow_discovery_contract_tests.rs"]
mod openapi_flow_discovery_contract_tests;
#[path = "openapi_flow_run_operation_contract_tests.rs"]
mod openapi_flow_run_operation_contract_tests;
#[path = "openapi_flow_schema_contract_tests.rs"]
mod openapi_flow_schema_contract_tests;
#[path = "openapi_mounted_rest_operations_contract_tests.rs"]
mod openapi_mounted_rest_operations_contract_tests;

#[test]
fn openapi_document_declares_capabilities_and_package_version() {
    let document = openapi_document();

    assert_eq!(
        document["x-capabilities"],
        serde_json::json!(["scoped-token"])
    );
    assert_eq!(document["info"]["version"], env!("CARGO_PKG_VERSION"));
}
