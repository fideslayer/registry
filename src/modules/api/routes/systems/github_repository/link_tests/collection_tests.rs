use super::*;

/// Adds or renames one repository of the System through the collection endpoint.
async fn add(base: &str, repository_id: &str, repository: &str) {
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/{repository_id}");
    let body = json!({ "repository": repository });
    put(&url, "allowed", body, StatusCode::OK).await;
}

/// Lists the linked repositories as `id name` in the order of the response.
async fn listed(base: &str) -> Vec<String> {
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories");
    let read = reqwest::Client::new().get(&url).bearer_auth("allowed");
    let body: Vec<Value> = read.send().await.unwrap().json().await.unwrap();
    let text = |link: &Value, key: &str| link[key].as_str().unwrap().to_string();
    body.iter()
        .map(|link| {
            format!(
                "{} {}",
                text(link, "repository_id"),
                text(link, "repository")
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn repositories_are_added_renamed_listed_and_removed_one_by_one() {
    let (_state, base) = fixture().await;
    assert_eq!(listed(&base).await, Vec::<String>::new());
    add(&base, "123", "owner/web").await;
    add(&base, "456", "owner/api").await;
    assert_eq!(listed(&base).await, ["456 owner/api", "123 owner/web"]);
    add(&base, "123", "owner/app").await;
    assert_eq!(listed(&base).await, ["456 owner/api", "123 owner/app"]);
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/456");
    bare(Method::DELETE, &url, "allowed", StatusCode::NO_CONTENT).await;
    assert_eq!(listed(&base).await, ["123 owner/app"]);
    bare(Method::DELETE, &url, "allowed", StatusCode::NOT_FOUND).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_collection_requires_permission_and_a_valid_identity() {
    let (_state, base) = fixture().await;
    let links = format!("{base}/systems/{SYSTEM_ID}/github-repositories");
    let url = format!("{links}/789");
    let valid = json!({"repository": "owner/name"});
    put(&url, "denied", valid.clone(), StatusCode::FORBIDDEN).await;
    bare(Method::GET, &links, "denied", StatusCode::FORBIDDEN).await;
    bare(Method::DELETE, &url, "denied", StatusCode::FORBIDDEN).await;
    let leading_zero = format!("{links}/0789");
    put(&leading_zero, "allowed", valid, StatusCode::BAD_REQUEST).await;
    let extra_segment = json!({"repository": "owner/a/b"});
    put(&url, "allowed", extra_segment, StatusCode::BAD_REQUEST).await;
    bare(
        Method::DELETE,
        &leading_zero,
        "allowed",
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert_eq!(listed(&base).await, Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_single_endpoint_refuses_after_the_collection_adds_a_second_repository() {
    let (_state, base) = fixture().await;
    let single = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    add(&base, "123", "owner/web").await;
    bare(Method::GET, &single, "allowed", StatusCode::OK).await;
    add(&base, "456", "owner/api").await;
    bare(Method::GET, &single, "allowed", StatusCode::CONFLICT).await;
    bare(Method::DELETE, &single, "allowed", StatusCode::CONFLICT).await;
    let body = json!({"repository_id": "123", "repository": "owner/web"});
    put(&single, "allowed", body, StatusCode::CONFLICT).await;
    assert_eq!(listed(&base).await, ["456 owner/api", "123 owner/web"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_absent_gate_value_stays_and_null_returns_to_the_value_of_the_system() {
    let (_state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/123");
    let single = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    let own = json!({"repository": "owner/web", "pr_gate_enforcement": false, "approval_scope": "pull_request"});
    put(&url, "allowed", own, StatusCode::OK).await;
    assert_eq!(gate_values(&base).await, json!([false, "pull_request"]));
    // The single endpoint does not know the values, so it does not change them.
    let rename = json!({"repository_id": "123", "repository": "owner/app"});
    put(&single, "allowed", rename, StatusCode::OK).await;
    assert_eq!(listed(&base).await, ["123 owner/app"]);
    assert_eq!(gate_values(&base).await, json!([false, "pull_request"]));
    let wrong = json!({"repository": "owner/app", "approval_scope": "always"});
    put(&url, "allowed", wrong, StatusCode::BAD_REQUEST).await;
    assert_eq!(gate_values(&base).await, json!([false, "pull_request"]));
    // A request that does not name the values keeps them.
    add(&base, "123", "owner/renamed").await;
    assert_eq!(gate_values(&base).await, json!([false, "pull_request"]));
    let one = json!({"repository": "owner/app", "pr_gate_enforcement": null});
    put(&url, "allowed", one, StatusCode::OK).await;
    assert_eq!(gate_values(&base).await, json!([null, "pull_request"]));
    let other = json!({"repository": "owner/app", "approval_scope": null});
    put(&url, "allowed", other, StatusCode::OK).await;
    assert_eq!(gate_values(&base).await, json!([null, null]));
}

/// Reads the gate values of the only link.
async fn gate_values(base: &str) -> Value {
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    let read = reqwest::Client::new().get(&url).bearer_auth("allowed");
    let link: Value = read.send().await.unwrap().json().await.unwrap();
    json!([link["pr_gate_enforcement"], link["approval_scope"]])
}

/// Counts the link rows of the test System, whether or not the System is deleted.
fn link_rows(state: &AppState) -> i64 {
    let system = uuid::Uuid::parse_str(SYSTEM_ID).unwrap();
    let count = "SELECT count(*) FROM system_github_repositories WHERE system_id = $1";
    state
        .with_db(|db| Ok(db.query_one(count, &[&system])?.get::<_, i64>(0)))
        .expect("count links")
}

/// Marks the test System deleted, as a System delete does.
fn tombstone(state: &AppState) {
    let system = uuid::Uuid::parse_str(SYSTEM_ID).unwrap();
    let mark = "UPDATE systems SET deleted_at = '2026-01-01T00:00:00Z' WHERE id = $1";
    state
        .with_db(|db| Ok(db.execute(mark, &[&system])?))
        .expect("mark deleted");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_to_a_deleted_system_is_refused_and_stores_nothing() {
    let (state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/123");
    tombstone(&state);
    // Authorization refuses a deleted System with 403; the write never reaches storage.
    put(
        &url,
        "allowed",
        json!({"repository": "owner/web"}),
        StatusCode::FORBIDDEN,
    )
    .await;
    assert_eq!(link_rows(&state), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_added_during_a_system_delete_does_not_survive_it() {
    let (state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/123");
    let add = async {
        let body = json!({"repository": "owner/web"});
        let answer = reqwest::Client::new()
            .put(&url)
            .bearer_auth("allowed")
            .json(&body)
            .send()
            .await
            .unwrap();
        // The add lands before the delete (OK), or the deleted System answers 403 or 404. No other answer.
        assert!(matches!(
            answer.status(),
            StatusCode::OK | StatusCode::NOT_FOUND | StatusCode::FORBIDDEN
        ));
    };
    let delete = async {
        crate::modules::api::service::systems_service::system_github_repository::delete_system_and_links(&state, SYSTEM_ID)
            .unwrap()
    };
    let ((), deleted) = tokio::join!(add, delete);
    assert!(deleted);
    assert_eq!(link_rows(&state), 0);
}
