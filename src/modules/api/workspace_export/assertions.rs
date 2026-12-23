/// Captures persisted exported resources, including metadata omitted from export.
fn export_storage_snapshot(state: &AppState) -> serde_json::Value {
    let systems = systems_repository::load_systems_for_workspace(state, "workspace-main")
        .expect("stored systems");
    state
        .with_db(|db| {
            Ok(serde_json::json!({
                "systems": systems,
                "flows": load_flows(db)?,
                "environments": load_environment_settings(db, "workspace-main")?,
            }))
        })
        .expect("stored resources")
}

/// Checks exact response bytes, no persisted mutations, and Workspace rejection.
async fn assert_repeated_export_is_read_only(state: &Arc<AppState>, first: &[u8]) {
    let before = export_storage_snapshot(state);
    let Json(repeated) = export_workspace(
        axum::extract::State(Arc::clone(state)),
        Path("workspace-main".to_string()),
        auth_test_support::auth_headers("caller-token"),
    )
    .await
    .expect("repeated export");
    assert_eq!(first, serde_json::to_vec(&repeated).unwrap());
    assert!(export_workspace(
        axum::extract::State(Arc::clone(state)),
        Path("unauthorized-workspace".to_string()),
        auth_test_support::auth_headers("caller-token"),
    )
    .await
    .is_err());
    assert_eq!(before, export_storage_snapshot(state));
}
