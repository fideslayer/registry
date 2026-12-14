use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn report_crud_openapi_contract_uses_typed_utoipa_schemas() {
    let document = openapi_document();
    let reports = &document["paths"]["/api/v1/reports"];
    let report = &document["paths"]["/api/v1/reports/{report_id}"];
    assert_eq!(
        reports["post"]["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/CreateReportRequest"
    );
    assert_eq!(
        reports["get"]["responses"]["200"]["content"]["application/json"]["schema"]["items"]
            ["$ref"],
        "#/components/schemas/Report"
    );
    for method in ["get", "put", "delete"] {
        assert_eq!(
            report[method]["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/Report",
            "{method} Report response"
        );
    }
    assert_eq!(
        document["components"]["schemas"]["CreateReportRequest"]["required"],
        serde_json::json!(["system_id", "name", "template"])
    );
}
