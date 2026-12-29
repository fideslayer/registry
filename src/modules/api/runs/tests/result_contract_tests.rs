use crate::modules::api::service::mcp_tool_catalog::MUTATING_TOOLS;

#[test]
fn submit_run_result_is_in_openapi_document() {
    let document = crate::modules::api::routes::openapi::openapi_document();

    assert!(!document["paths"]["/api/v1/runs/{run_id}/result"]["post"].is_null());
}

#[test]
fn submit_run_result_is_a_mutating_mcp_tool() {
    let tool = MUTATING_TOOLS
        .iter()
        .find(|(name, _, _)| *name == "submit_run_result");

    assert_eq!(tool.map(|(_, _, mutating)| *mutating), Some(true));
}
