use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn every_openapi_operation_has_non_empty_responses() {
    let document = openapi_document();
    for (path, item) in document["paths"].as_object().expect("OpenAPI paths") {
        for (method, operation) in item.as_object().expect("path item") {
            let responses = operation["responses"]
                .as_object()
                .expect("OpenAPI operation responses");
            assert!(
                !responses.is_empty(),
                "empty responses for {} {}",
                method.to_uppercase(),
                path
            );
            for (status, response) in responses {
                let description = response["description"].as_str().unwrap_or("");
                assert!(
                    !description.trim().is_empty(),
                    "blank response description for {} {} {}",
                    method.to_uppercase(),
                    path,
                    status
                );
            }
        }
    }
}
