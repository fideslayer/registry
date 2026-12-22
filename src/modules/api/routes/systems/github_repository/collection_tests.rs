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
