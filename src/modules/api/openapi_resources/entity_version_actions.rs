use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn explicit_flow_and_report_version_actions_are_in_the_openapi_contract() {
    let document = openapi_document();
    for path in [
        "/api/v1/flows/{flow_id}/versions",
        "/api/v1/reports/{report_id}/versions",
    ] {
        assert!(
            document["paths"][path]["get"].is_object(),
            "missing GET {path}"
        );
        assert!(
            document["paths"][path]["post"].is_object(),
            "missing POST {path}"
        );
        assert_eq!(
            document["paths"][path]["post"]["responses"]["200"]["content"]["application/json"]
                ["schema"]["$ref"],
            "#/components/schemas/EntityVersion"
        );
    }
}
