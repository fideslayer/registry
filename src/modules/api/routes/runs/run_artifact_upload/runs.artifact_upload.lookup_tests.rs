use super::load_run_artifacts;

/// Needs `TEST_DATABASE_URL`; uploads with equal `created_at` must list in `id` order.
#[test]
fn equal_upload_times_list_by_artifact_id() {
    let mut db = crate::modules::api::service_tests::test_database();
    db.batch_execute(
        "CREATE TABLE flows (id TEXT PRIMARY KEY, data TEXT NOT NULL, created_at TEXT NOT NULL);
         CREATE TABLE runs (id TEXT PRIMARY KEY, flow_id TEXT NOT NULL REFERENCES flows(id), data TEXT NOT NULL, created_at TEXT NOT NULL);
         INSERT INTO flows (id, data, created_at) VALUES ('flow-order', '{}', '2026-12-26T00:00:00Z');
         INSERT INTO runs (id, flow_id, data, created_at) VALUES ('run-order', 'flow-order', '{}', '2026-12-26T00:00:00Z');",
    )
    .expect("parent rows");
    db.batch_execute(include_str!(
        "../../../../../../migrations/V35__run_artifacts.sql"
    ))
    .expect("run_artifacts table");
    for id in ["art-c", "art-a", "art-b"] {
        db.execute(
            "INSERT INTO run_artifacts (id, run_id, kind, name, content_type, size_bytes, path, created_at) \
             VALUES ($1, 'run-order', 'screenshot', $1, 'image/png', 1, $2, '2026-12-26T00:00:00Z')",
            &[&id, &format!("{id}.png")],
        )
        .expect("artifact row");
    }
    let names: Vec<String> = load_run_artifacts(&mut db, "run-order")
        .expect("artifacts")
        .iter()
        .map(|artifact| artifact["name"].as_str().expect("name").to_string())
        .collect();
    assert_eq!(names, ["art-a", "art-b", "art-c"]);
}
