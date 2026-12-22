/// Asserts the nested Workspace export response returned to an authorized caller.
pub(super) fn assert_workspace_export_response_contract(export: &serde_json::Value) {
    assert_eq!(
        export,
        &serde_json::json!({
            "version": "2.0.0",
            "systems": [{
                "name": "Checkout",
                "flows": [
                    {
                        "name": "Account flow",
                        "instructions": "Create an account."
                    },
                    {
                        "name": "Checkout flow",
                        "instructions": "Complete checkout.",
                        "mermaid_flowchart": "flowchart TD\nStart --> Complete",
                        "tags": ["checkout", "smoke"]
                    }
                ],
                "environments": {
                    "staging": {
                        "prompt": "Use staging checkout."
                    }
                }
            }],
            "shared_environments": {
                "staging": {
                    "prompt": "go test staging"
                }
            }
        }),
    );
}
