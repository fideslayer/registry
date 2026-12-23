// Signed-link half of the real check: the uploaded bytes are served by a signed link, and a link with a
// bad signature or a passed `exp` is refused.
//
// `REGISTRY_ARTIFACT_URL_KEY` is process-wide. temp_env holds a global lock while it sets the variable,
// so every test that sets the key is serialized, and no test in this suite reads the key outside one.

/// Key the signed-link tests sign with. It is set in the environment only while a test runs.
const SIGNED_KEY: &str = "upload-signed-link-test-key-0123456789";

/// Runs `test` on a multi-thread runtime with the signing key set to `SIGNED_KEY`.
fn with_signed_key(test: impl std::future::Future<Output = ()>) {
    temp_env::with_var(SIGNING_KEY_ENV, Some(SIGNED_KEY), || {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("runtime built")
            .block_on(test);
    });
}

/// Returns the signed link path for the upload at `url`, signed with `key` until `expires_at`.
fn signed_path(key: &str, url: &str, expires_at: u64) -> String {
    let relative = url.trim_start_matches("/artifacts/");
    let signature = sign(key, "workspace-main", relative, expires_at);
    format!("/api/v1/workspaces/workspace-main/artifacts/{relative}?exp={expires_at}&sig={signature}")
}

#[test]
fn uploaded_png_is_served_by_a_signed_link_for_its_workspace() {
    with_signed_key(async {
        let fixture = upload_real_png("artifact-upload-signed").await;
        let link = signed_path(SIGNED_KEY, &fixture.url, now_secs() + SIGNED_URL_TTL_SECS);
        let request = axum::http::Request::builder().uri(&link).body(Body::empty()).expect("request built");
        let (status, served) = send_request(fixture.app(), request).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(served, UPLOAD_PNG);
    });
}

#[test]
fn signed_link_is_refused_for_a_bad_signature_a_wrong_key_or_a_passed_exp() {
    with_signed_key(async {
        let fixture = upload_real_png("artifact-upload-signed-refused").await;
        let valid = signed_path(SIGNED_KEY, &fixture.url, now_secs() + SIGNED_URL_TTL_SECS);
        let tampered = valid.replace("sig=", "sig=0");
        let wrong_key = signed_path("another-upload-signed-link-key-0123456789", &fixture.url, now_secs() + SIGNED_URL_TTL_SECS);
        let expired = signed_path(SIGNED_KEY, &fixture.url, now_secs().saturating_sub(1));

        for (label, link, expected) in [
            ("valid", valid, StatusCode::OK),
            ("tampered signature", tampered, StatusCode::FORBIDDEN),
            ("signed with another key", wrong_key, StatusCode::FORBIDDEN),
            ("exp already passed", expired, StatusCode::FORBIDDEN),
        ] {
            let request = axum::http::Request::builder().uri(&link).body(Body::empty()).expect("request built");
            let (status, _) = send_request(fixture.app(), request).await;
            assert_eq!(status, expected, "{label}");
        }
    });
}
