use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn list_runs_openapi_operation_documents_optional_system_and_flow_filters() {
    let document = openapi_document();
    let parameters = &document["paths"]["/api/v1/runs"]["get"]["parameters"];

    let system_id_param = parameters
        .as_array()
        .expect("parameters array")
        .iter()
        .find(|param| param["name"] == "system_id")
        .expect("system_id query parameter is documented");
    assert_eq!(system_id_param["in"], "query");
    assert_eq!(system_id_param["required"], false);
    assert_eq!(system_id_param["schema"]["type"], "string");

    let flow_id_param = parameters
        .as_array()
        .expect("parameters array")
        .iter()
        .find(|param| param["name"] == "flow_id")
        .expect("flow_id query parameter is documented");
    assert_eq!(flow_id_param["in"], "query");
    assert_eq!(flow_id_param["required"], false);
    assert_eq!(flow_id_param["schema"]["type"], "string");
}
