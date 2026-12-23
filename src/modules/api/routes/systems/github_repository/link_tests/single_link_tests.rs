use super::*;
use crate::modules::api::service::systems_service::system_github_repository::load_links;

/// Adds a link directly, because the single endpoint keeps one link per System.
fn insert(state: &AppState, repository_id: &str) {
    let system = uuid::Uuid::parse_str(SYSTEM_ID).unwrap();
    let sql = "INSERT INTO system_github_repositories VALUES ($1, $2, $3, '2026-01-01T00:00:00Z')";
    let name = format!("owner/repo-{repository_id}");
    state
        .with_db(|db| Ok(db.execute(sql, &[&system, &repository_id, &name])?))
        .expect("insert link");
}

/// Lists the linked repository ids of the System.
fn linked(state: &AppState) -> Vec<String> {
    let links = load_links(state, SYSTEM_ID).expect("links");
    links.into_iter().map(|link| link.repository_id).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_put_replaces_the_only_link() {
    let (state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    insert(&state, "1");
    let body = json!({"repository_id": "3", "repository": "owner/repo-3"});
    put(&url, "allowed", body, StatusCode::OK).await;
    assert_eq!(linked(&state), ["3"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_single_endpoint_refuses_a_system_with_two_links() {
    let (state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    insert(&state, "1");
    insert(&state, "2");
    bare(Method::GET, &url, "allowed", StatusCode::CONFLICT).await;
    bare(Method::DELETE, &url, "allowed", StatusCode::CONFLICT).await;
    for repository_id in ["1", "3"] {
        let body = json!({"repository_id": repository_id, "repository": "owner/other"});
        put(&url, "allowed", body, StatusCode::CONFLICT).await;
    }
    assert_eq!(linked(&state), ["1", "2"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn deleting_a_system_removes_both_links() {
    let (state, base) = fixture().await;
    insert(&state, "1");
    insert(&state, "2");
    let system = format!("{base}/systems/{SYSTEM_ID}");
    bare(Method::DELETE, &system, "allowed", StatusCode::NO_CONTENT).await;
    let count = "SELECT 1 FROM system_github_repositories";
    let rows = state.with_db(|db| Ok(db.query(count, &[])?.len()));
    assert_eq!(rows.expect("count"), 0);
}
