// Real check: a ready local_agent Run takes a PNG upload over the router, and the bytes come back
// through evidence (artifacts, artifact_summary, artifact_manifest) and the returned url.

#[tokio::test(flavor = "multi_thread")]
async fn uploaded_png_is_listed_in_evidence_and_served_from_its_url() {
    let (app, state, auth_mock, url) = upload_real_png("artifact-upload-real-check").await;

    let (status, bytes) = send_request(
        &app,
        gateway_request("GET", "/api/v1/runs/run-1/evidence", "upload-evidence", Body::empty()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&bytes));
    let evidence: serde_json::Value = serde_json::from_slice(&bytes).expect("evidence json");
    let cites = |list: &str| {
        evidence[list]
            .as_array()
            .expect("list")
            .iter()
            .any(|item| item["url"] == url.as_str())
    };
    assert!(cites("artifacts") && cites("artifact_manifest"));
    let slot = evidence["artifact_summary"]
        .as_array()
        .expect("summary")
        .iter()
        .find(|item| item["kind"] == "screenshot")
        .expect("screenshot slot");
    assert_eq!(slot["status"], "ready");
    assert_eq!(slot["url"], url.as_str());

    let anonymous = axum::http::Request::builder().uri(&url).body(Body::empty()).expect("request built");
    let (status, _) = send_request(&app, anonymous).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, served) = send_request(&app, gateway_request("GET", &url, "upload-read", Body::empty())).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(served, UPLOAD_PNG);

    auth_mock.abort();
    drop(app);
    drop_state(state);
}
