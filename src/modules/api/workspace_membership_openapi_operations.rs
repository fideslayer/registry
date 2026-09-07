use super::*;

#[test]
fn workspace_membership_openapi_operations_preserve_documented_success_responses() {
    let document = openapi_document();
    let operations = [
        (
            "get",
            "/api/v1/workspaces/{workspace_id}/memberships",
            "Workspace memberships",
        ),
        (
            "post",
            "/api/v1/workspaces/{workspace_id}/memberships",
            "Created workspace membership",
        ),
        (
            "patch",
            "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
            "Updated workspace membership",
        ),
        (
            "delete",
            "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
            "Deleted workspace membership",
        ),
    ];

    for (method, path, description) in operations {
        let response = &document["paths"][path][method]["responses"]["200"];
        assert_eq!(response["description"], serde_json::json!(description));
    }
}
