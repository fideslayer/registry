#[path = "flow_detail_openapi_operations.rs"]
mod flow_detail_openapi_operations;
#[path = "flow_openapi_schema_constraints.rs"]
mod flow_openapi_schema_constraints;
#[path = "workspace_membership_openapi_operations.rs"]
mod workspace_membership_openapi_operations;

include!("api_versioning_tests_parts/part_1.rs");
include!("api_versioning_tests_parts/part_2.rs");
