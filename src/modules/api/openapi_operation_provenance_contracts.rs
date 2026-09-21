use crate::modules::api::routes::openapi::documented_rest_operations;

#[test]
fn every_rest_operation_is_utoipa_derived() {
    assert!(documented_rest_operations().is_empty());
}
