async fn assert_reimport_and_update(client: &reqwest::Client, api_url: &str, database_url: &str, baseline_flows: i64) {
    let repeated = plan(client, api_url).await;
    assert_eq!(repeated["summary"]["flows_create"], 0, "import identity, counts, and stale approval must agree");
    assert_eq!(repeated["summary"]["flows_unchanged"], 1, "import identity, counts, and stale approval must agree");
    let id = repeated["flows"][0]["id"].clone();
    let response = decide(client, api_url, repeated["plan_id"].as_str().expect("plan"), "approve").await;
    assert_eq!(response.status(), reqwest::StatusCode::OK, "import identity, counts, and stale approval must agree");
    assert_eq!(count_rows(database_url, "flows").await, baseline_flows + 1, "import identity, counts, and stale approval must agree");
    let mut changed = import_document();
    changed["systems"][0]["flows"][0]["instructions"] = json!("Complete updated payment");
    let update = plan_document(client, api_url, &changed).await;
    assert_eq!(update["summary"]["flows_update"], 1, "import identity, counts, and stale approval must agree");
    assert_eq!(update["flows"][0]["id"], id, "import identity, counts, and stale approval must agree");
    let stale_update = plan_document(client, api_url, &changed).await;
    let response = decide(client, api_url, update["plan_id"].as_str().expect("plan"), "approve").await;
    assert_eq!(response.status(), reqwest::StatusCode::OK, "import identity, counts, and stale approval must agree");
    let stale = decide(client, api_url, stale_update["plan_id"].as_str().expect("plan"), "approve").await;
    assert_eq!(stale.status(), reqwest::StatusCode::CONFLICT, "import identity, counts, and stale approval must agree");
    let after = plan_document(client, api_url, &changed).await;
    assert_eq!(after["summary"]["flows_unchanged"], 1, "import identity, counts, and stale approval must agree");
    assert_eq!(after["flows"][0]["id"], id, "import identity, counts, and stale approval must agree");
    assert_eq!(count_rows(database_url, "flows").await, baseline_flows + 1, "import identity, counts, and stale approval must agree");
}
