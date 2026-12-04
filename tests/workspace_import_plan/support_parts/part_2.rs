async fn decide(
    client: &reqwest::Client,
    api_url: &str,
    plan_id: &str,
    decision: &str,
) -> reqwest::Response {
    client
        .post(format!(
            "{api_url}/workspaces/workspace-main/import/plans/{plan_id}/decision"
        ))
        .bearer_auth("user-token")
        .json(&json!({"decision": decision}))
        .send()
        .await
        .expect("decision response")
}

async fn count_rows(database_url: &str, table: &'static str) -> i64 {
    let database_url = database_url.to_string();
    tokio::task::spawn_blocking(move || {
        let mut db = Client::connect(&database_url, NoTls).expect("connect registry db");
        db.query_one(&format!("SELECT count(*) FROM {table}"), &[])
            .expect("count rows")
            .get(0)
    })
    .await
    .expect("count worker")
}

async fn update_environment_prompt(database_url: &str, prompt: &str) {
    let database_url = database_url.to_string();
    let prompt = prompt.to_string();
    tokio::task::spawn_blocking(move || {
        let mut db = Client::connect(&database_url, NoTls).expect("connect registry db");
        db.execute(
            "UPDATE environments SET initial_prompt = $1 WHERE environment_key = 'import-preview'",
            &[&prompt],
        )
        .expect("update environment prompt");
    })
    .await
    .expect("join environment update");
}
