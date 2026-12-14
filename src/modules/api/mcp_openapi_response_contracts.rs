use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn mcp_openapi_response_contract_is_descriptive_and_typed() {
    let document = openapi_document();
    let response = &document["paths"]["/mcp"]["post"]["responses"]["200"];
    assert_eq!(response["description"], "MCP JSON-RPC response");
    assert!(
        response["content"].is_object(),
        "missing MCP 200 response body"
    );
}
