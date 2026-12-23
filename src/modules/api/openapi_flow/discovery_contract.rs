use super::*;

#[test]
fn flow_discovery_routes_use_the_registry_contract() {
    let document = openapi_document();
    assert!(document["paths"]["/api/v1/flows"]["get"].is_object());
    assert!(document["paths"]["/api/v1/flows/create-after-discovery"]["post"].is_object());
    assert!(document["paths"]["/api/v1/mcp/flows/discover"].is_null());
    assert!(document["paths"]["/api/v1/mcp/flows/create"].is_null());
    assert!(document["components"]["schemas"]["McpFlowDiscoveryRequest"].is_null());
    assert!(document["components"]["schemas"]["McpFlowDiscoveryResponse"].is_null());
}
