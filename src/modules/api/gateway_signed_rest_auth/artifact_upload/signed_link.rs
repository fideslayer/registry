// Signed-link half of the real check: the uploaded bytes are served by a signed link.

#[test]
fn uploaded_png_is_served_by_a_signed_link_for_its_workspace() {
    temp_env::with_var(SIGNING_KEY_ENV, Some(SIGNED_KEY), || {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("runtime built")
            .block_on(async {
                let (app, state, auth_mock, url) = upload_real_png("artifact-upload-signed").await;
                let relative = url.trim_start_matches("/artifacts/");
                let expires_at = now_secs() + SIGNED_URL_TTL_SECS;
                let signature = sign(SIGNED_KEY, "workspace-main", relative, expires_at);
                let link = format!(
                    "/api/v1/workspaces/workspace-main/artifacts/{relative}?exp={expires_at}&sig={signature}"
                );
                let (status, served) = send_request(&app, axum::http::Request::builder().uri(&link).body(Body::empty()).expect("request built")).await;
                assert_eq!(status, StatusCode::OK);
                assert_eq!(served, UPLOAD_PNG);
                auth_mock.abort();
                drop(app);
                drop_state(state);
            });
    });
}

const SIGNED_KEY: &str = "upload-signed-link-test-key-0123456789";
