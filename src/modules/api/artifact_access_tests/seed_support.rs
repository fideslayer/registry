use std::sync::Arc;

use super::*;

const SYSTEM_A: &str = "00000000-0000-0000-0000-00000000000a";

/// Saves a system in `ws-1` whose run records `run-1/trace.zip`, plus one unrecorded file.
pub(crate) fn seed(state: &Arc<AppState>, root: &std::path::Path) {
    let system = System {
        id: SYSTEM_A.to_string(),
        name: "Alpha".to_string(),
        workspace_id: "ws-1".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(state, &system).expect("system saved");
    std::fs::create_dir_all(root.join("run-1")).expect("dir created");
    std::fs::write(root.join("run-1/trace.zip"), b"zip").expect("artifact written");
    std::fs::write(root.join("unrecorded.zip"), b"zip").expect("artifact written");
    std::fs::write(root.join("run-upload-unowned.zip"), b"zip").expect("artifact written");
    std::fs::write(root.join("run-upload-owned.zip"), b"zip").expect("artifact written");
    let mut stored = stored_run_for_test();
    stored.manager_last_result = Some(serde_json::json!({ "container": { "artifacts": [{
        "path": root.join("run-1/trace.zip"), "url": "/artifacts/run-1/trace.zip"
    }, {
        "path": root.join("run-1/gone.zip"), "url": "/artifacts/run-1/gone.zip"
    }, {
        "path": root.join("run-upload-unowned.zip"), "url": "/artifacts/run-upload-unowned.zip"
    }] } }));
    let mut flow = flow_for_test();
    flow.system_id = Some(SYSTEM_A.to_string());
    state
        .with_db(|db| {
            save_flow_for_test(db, &flow)?;
            save_run_for_test(db, &stored)?;
            db.execute(
                "INSERT INTO run_artifacts (id, run_id, kind, name, content_type, size_bytes, path, created_at) \
                 VALUES ('upload-owned', 'run-1', 'evidence', 'owned.zip', 'application/zip', 3, \
                 'run-upload-owned.zip', '2026-08-10T00:00:00Z')",
                &[],
            )?;
            Ok(())
        })
        .expect("run seeded");
}
