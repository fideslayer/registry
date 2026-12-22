use axum::response::IntoResponse;
use postgres::NoTls;

use super::super::db_response::DB_ERROR_MESSAGE;
use crate::modules::api::service::ApiError;

/// Reads the status and the `error` text of an API error response.
fn error_response(error: ApiError) -> (u16, String) {
    let response = error.into_response();
    let status = response.status().as_u16();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime");
    let bytes = runtime
        .block_on(axum::body::to_bytes(response.into_body(), usize::MAX))
        .expect("response body");
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json body");
    (status, body["error"].as_str().expect("error text").to_string())
}

#[test]
fn a_driver_failure_answers_500_with_the_plain_message() {
    let error = postgres::Client::connect("postgres://127.0.0.1:1/none", NoTls)
        .err()
        .expect("nothing listens on port 1");
    let (status, text) = error_response(ApiError::Db(error));
    assert_eq!(status, 500);
    assert_eq!(text, DB_ERROR_MESSAGE);
}

#[test]
fn a_violated_constraint_does_not_reach_the_client() {
    let mut db = crate::modules::api::service_tests::test_database();
    db.batch_execute("CREATE TABLE guard (v TEXT CHECK (v IN ('a')))")
        .expect("table");
    let error = db
        .batch_execute("INSERT INTO guard VALUES ('b')")
        .expect_err("the CHECK rejects the row");
    let (status, text) = error_response(ApiError::from(error));
    assert_eq!(status, 500);
    assert_eq!(text, DB_ERROR_MESSAGE);
    assert!(!text.contains("guard"), "no table or constraint name");
}

#[test]
fn other_errors_keep_their_own_text() {
    let (status, text) = error_response(ApiError::BadRequest("name is blank".to_string()));
    assert_eq!((status, text.as_str()), (400, "bad request: name is blank"));
}
