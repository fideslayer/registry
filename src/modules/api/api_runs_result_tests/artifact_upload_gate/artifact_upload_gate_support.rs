use super::*;
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::request::UploadRunArtifactRequest;
use base64::{engine::general_purpose::STANDARD, Engine};

/// PNG signature bytes used as a small valid upload.
pub(super) const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Removes the per-test artifacts folder when the test ends.
pub(super) struct ArtifactsDirGuard(std::path::PathBuf);

impl Drop for ArtifactsDirGuard {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("artifacts folder removed");
    }
}

/// Seeds one Flow and Run in a fresh database and returns the state with the Run id.
/// Keep the returned guard alive for the whole test so the artifacts folder is removed after it.
pub(super) fn seeded(name: &str, mut run: Run) -> (AppState, String, ArtifactsDirGuard) {
    let artifacts_dir =
        std::env::temp_dir().join(format!("run-artifact-gate-{}-{name}", std::process::id()));
    let state = AppState::new(Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: artifacts_dir.clone(),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: "http://127.0.0.1:1".to_string(),
            auth_service_api_key: "unused".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    })
    .expect("state");
    run.id = format!("run-{}", uuid::Uuid::new_v4());
    run.flow_id = format!("flow-{}", uuid::Uuid::new_v4());
    let (run_id, flow_id) = (run.id.clone(), run.flow_id.clone());
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                &[
                    &flow_id,
                    &format!(
                        r#"{{"id":"{flow_id}","name":"F","created_at":"2026-08-10T00:00:00Z"}}"#
                    ),
                    &"2026-08-10T00:00:00Z",
                ],
            )?;
            save_run(
                db,
                &StoredRun {
                    run,
                    manager_current: None,
                    manager_last_result: None,
                    manager_langsmith: None,
                    trace_id: None,
                    traceparent: None,
                    harness_job_id: None,
                    child_results: None,
                },
            )
        })
        .expect("seed");
    (state, run_id, ArtifactsDirGuard(artifacts_dir))
}

pub(super) fn png_upload(name: &str) -> UploadRunArtifactRequest {
    UploadRunArtifactRequest {
        kind: "screenshot".to_string(),
        name: name.to_string(),
        content_type: "image/png".to_string(),
        data_base64: STANDARD.encode(PNG),
    }
}

pub(super) fn ready_local_agent() -> Run {
    local_agent_run()
}
