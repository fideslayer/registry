//! End-to-end contract coverage for Registry-owned workspace import plans.

use std::{env, fs, sync::Arc};

use postgres::{Client, NoTls};
use registry::modules::api::{
    routes::router::build_router,
    service::{AppState, Settings},
};
use serde_json::{json, Value};
use uuid::Uuid;

fn create_database() -> (String, String) {
    let base_url = env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
    let mut admin_url = url::Url::parse(&base_url).expect("parse test database url");
    admin_url.set_path("/postgres");
    let database_name = format!("registry_import_plan_{}", Uuid::new_v4().simple());
    let mut database_url = admin_url.clone();
    database_url.set_path(&format!("/{database_name}"));
    let mut admin = Client::connect(admin_url.as_str(), NoTls).expect("connect to test postgres");
    admin
        .batch_execute(&format!("CREATE DATABASE {database_name}"))
        .expect("create test database");
    (admin_url.to_string(), database_url.to_string())
}

fn drop_database(admin_url: &str, database_url: &str) {
    let database_url = url::Url::parse(database_url).expect("parse database url");
    let database_name = database_url.path().trim_start_matches('/');
    let mut admin = Client::connect(admin_url, NoTls).expect("connect to test postgres");
    admin
        .batch_execute(&format!("DROP DATABASE {database_name} WITH (FORCE)"))
        .expect("drop test database");
}

async fn spawn_auth_service() -> (String, tokio::task::JoinHandle<()>) {
    let app = axum::Router::new().fallback(|| async { axum::http::StatusCode::OK });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind auth service");
    let address = listener.local_addr().expect("auth service address");
    let task = tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("serve auth service");
    });
    (format!("http://{address}"), task)
}

async fn spawn_registry(
    database_url: &str,
    auth_url: &str,
) -> (String, tokio::task::JoinHandle<()>) {
    let artifacts_dir = env::temp_dir().join(format!("registry-import-plan-{}", Uuid::new_v4()));
    env::set_var("API_DATABASE_URL", database_url);
    env::set_var("API_ARTIFACTS_DIR", &artifacts_dir);
    env::set_var("AUTH_SERVICE_URL", auth_url);
    env::set_var("AUTH_SERVICE_API_KEY", "test-service-key");
    let state = Arc::new(AppState::new(Settings::from_env().expect("settings")).expect("state"));
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind registry");
    let address = listener.local_addr().expect("registry address");
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve registry");
        drop(fs::remove_dir_all(artifacts_dir));
    });
    (format!("http://{address}/api/v1"), task)
}

fn import_document() -> Value {
    json!({
        "version": 2,
        "systems": [{
            "name": "Storefront",
            "flows": [{"name": "Checkout", "skill": "Complete payment"}],
            "environments": {"import-preview": {"prompt": "Use staging"}}
        }]
    })
}

async fn plan_document(client: &reqwest::Client, api_url: &str, document: &Value) -> Value {
    let response = client
        .post(format!("{api_url}/workspaces/workspace-main/import/plan"))
        .bearer_auth("user-token")
        .json(document)
        .send()
        .await
        .expect("plan response");
    let status = response.status();
    let body = response.text().await.expect("plan body");
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    serde_json::from_str(&body).expect("plan json")
}

async fn plan(client: &reqwest::Client, api_url: &str) -> Value {
    plan_document(client, api_url, &import_document()).await
}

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

#[test]
#[expect(
    clippy::tests_outside_test_module,
    clippy::too_many_lines,
    reason = "integration test targets are compiled only by Cargo's test harness"
)]
fn registry_plans_then_applies_or_denies_the_import() {
    let (admin_url, database_url) = create_database();
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    runtime.block_on(async {
        let (auth_url, auth_task) = spawn_auth_service().await;
        let (api_url, registry_task) = spawn_registry(&database_url, &auth_url).await;
        let client = reqwest::Client::new();
        let baseline_systems = count_rows(&database_url, "systems").await;
        let baseline_flows = count_rows(&database_url, "flows").await;
        let baseline_environments = count_rows(&database_url, "environments").await;

        let unauthorized = client
            .post(format!("{api_url}/workspaces/workspace-main/import/plan"))
            .json(&import_document())
            .send()
            .await
            .expect("unauthorized plan response");
        assert!(!unauthorized.status().is_success());

        let denied_plan = plan(&client, &api_url).await;
        assert_eq!(denied_plan["valid"], true, "{denied_plan}");
        assert_eq!(denied_plan["systems"][0]["action"], "create");
        assert_eq!(denied_plan["flows"][0]["action"], "create");
        assert_eq!(denied_plan["environments"][0]["action"], "create");
        let denied_plan_id = denied_plan["plan_id"].as_str().expect("plan id");
        assert_eq!(count_rows(&database_url, "systems").await, baseline_systems);
        assert_eq!(count_rows(&database_url, "flows").await, baseline_flows);
        assert_eq!(
            count_rows(&database_url, "environments").await,
            baseline_environments
        );

        let denied = decide(&client, &api_url, denied_plan_id, "deny").await;
        assert_eq!(denied.status(), reqwest::StatusCode::OK);
        assert_eq!(
            denied.json::<Value>().await.expect("deny body")["status"],
            "denied"
        );
        let replay = decide(&client, &api_url, denied_plan_id, "approve").await;
        assert_eq!(replay.status(), reqwest::StatusCode::CONFLICT);
        let wrong_workspace = client
            .post(format!(
                "{api_url}/workspaces/workspace-other/import/plans/{denied_plan_id}/decision"
            ))
            .bearer_auth("user-token")
            .json(&json!({"decision": "approve"}))
            .send()
            .await
            .expect("wrong workspace decision response");
        assert_eq!(wrong_workspace.status(), reqwest::StatusCode::NOT_FOUND);

        assert_eq!(count_rows(&database_url, "systems").await, baseline_systems);

        let approved_plan = plan(&client, &api_url).await;
        let approved_plan_id = approved_plan["plan_id"].as_str().expect("plan id");
        let approved = decide(&client, &api_url, approved_plan_id, "approve").await;
        let approved_status = approved.status();
        let approved_body = approved.text().await.expect("approve body");
        assert_eq!(approved_status, reqwest::StatusCode::OK, "{approved_body}");
        assert_eq!(
            serde_json::from_str::<Value>(&approved_body).expect("approve json")["status"],
            "applied"
        );

        assert_eq!(
            count_rows(&database_url, "systems").await,
            baseline_systems + 1
        );
        assert_eq!(count_rows(&database_url, "flows").await, baseline_flows + 1);
        assert_eq!(
            count_rows(&database_url, "environments").await,
            baseline_environments + 1
        );

        let blocked_document = json!({
            "version": 2,
            "systems": [{
                "name": "Back office",
                "flows": [],
                "environments": {"import-preview": {"prompt": "Take ownership"}}
            }]
        });
        let blocked_plan = plan_document(&client, &api_url, &blocked_document).await;
        assert_eq!(blocked_plan["valid"], false, "{blocked_plan}");
        assert_eq!(blocked_plan["environments"][0]["action"], "conflict");
        assert_eq!(
            blocked_plan["blockers"][0]["code"],
            "environment_ownership_conflict"
        );
        let blocked_approval = decide(
            &client,
            &api_url,
            blocked_plan["plan_id"].as_str().expect("blocked plan id"),
            "approve",
        )
        .await;
        assert_eq!(blocked_approval.status(), reqwest::StatusCode::CONFLICT);

        let stale_plan = plan(&client, &api_url).await;
        update_environment_prompt(&database_url, "Changed after planning").await;
        let stale = decide(
            &client,
            &api_url,
            stale_plan["plan_id"].as_str().expect("stale plan id"),
            "approve",
        )
        .await;
        assert_eq!(stale.status(), reqwest::StatusCode::CONFLICT);

        registry_task.abort();
        auth_task.abort();
        drop(registry_task.await);
        drop(auth_task.await);
    });
    drop(runtime);
    drop_database(&admin_url, &database_url);
}
