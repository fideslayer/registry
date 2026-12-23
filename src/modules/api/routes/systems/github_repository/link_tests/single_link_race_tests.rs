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

/// Replaces the link as a PUT does: takes the System row lock, swaps the link and holds the lock
/// until the test releases it. The thread holds its own connection, so the request is not blocked by it.
#[tokio::test(flavor = "multi_thread")]
async fn a_delete_that_waits_for_a_put_removes_the_link_the_put_wrote() {
    let (state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    insert(&state, "1");
    let database_url = state.settings.database_url.clone();
    let (locked_tx, locked_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let put = std::thread::spawn(move || {
        let mut db = postgres::Client::connect(&database_url, postgres::NoTls).expect("connect");
        let mut transaction = db.transaction().expect("begin");
        let id = uuid::Uuid::parse_str(SYSTEM_ID).unwrap();
        transaction
            .query("SELECT 1 FROM systems WHERE id = $1 FOR UPDATE", &[&id])
            .expect("lock");
        transaction
            .execute(
                "DELETE FROM system_github_repositories WHERE system_id = $1",
                &[&id],
            )
            .expect("unlink");
        transaction
            .execute(
                "INSERT INTO system_github_repositories VALUES ($1, '3', 'owner/repo-3', '2026-01-01T00:00:00Z')",
                &[&id],
            )
            .expect("link");
        locked_tx.send(()).expect("signal");
        release_rx.blocking_recv().expect("release");
        transaction.commit().expect("commit");
    });
    locked_rx.await.expect("locked");
    let delete = tokio::spawn(async move {
        bare(Method::DELETE, &url, "allowed", StatusCode::NO_CONTENT).await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    release_tx.send(()).expect("release");
    delete.await.expect("delete request");
    put.join().expect("put thread");
    assert_eq!(linked(&state), Vec::<String>::new());
}
