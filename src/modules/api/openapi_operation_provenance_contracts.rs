use crate::modules::api::routes::openapi::documented_rest_operations;

#[test]
fn every_rest_operation_is_utoipa_derived() {
    assert_eq!(documented_rest_operations(), Vec::new());
}
