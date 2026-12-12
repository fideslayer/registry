use super::*;

#[test]
fn workspace_invitation_openapi_operations_are_documented_under_the_v1_prefix() {
    let document = openapi_document();
    let paths = document["paths"]
        .as_object()
        .expect("OpenAPI document should expose paths");

    let collection = paths["/api/v1/workspaces/{workspace_id}/invitations"]
        .as_object()
        .expect("invitation collection path should be documented");
    let mut collection_methods = collection.keys().map(String::as_str).collect::<Vec<_>>();
    collection_methods.sort_unstable();
    assert_eq!(collection_methods, ["get", "post"]);

    let revocation = paths["/api/v1/workspaces/{workspace_id}/invitations/{invitation_id}"]
        .as_object()
        .expect("invitation revocation path should be documented");
    let revocation_methods = revocation.keys().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(revocation_methods, ["delete"]);
}
