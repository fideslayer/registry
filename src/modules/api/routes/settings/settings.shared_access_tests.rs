use super::*;
use std::collections::BTreeMap;
use crate::modules::api::service::EnvironmentRef;

fn shared(key: &str, prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse_scoped(None, key).expect("shared reference"),
        system_name: None,
        prompt: prompt.to_string(),
    }
}

fn settings(environments: Vec<DeploymentEnvironment>) -> EnvironmentSettings {
    EnvironmentSettings { environments }
}

#[test]
fn owner_of_another_workspace_is_not_owner_here() {
    let roles = BTreeMap::from([("ws-2".to_string(), "owner".to_string())]);

    assert!(is_workspace_owner(&roles, "ws-2"));
    assert!(!is_workspace_owner(&roles, "ws-1"));
}

#[test]
fn unchanged_shared_list_keeps_stored_rows_without_notice() {
    let stored = settings(vec![shared("prod", "Stored.")]);
    let requested = settings(vec![shared("prod", "Stored.")]);

    let (rows, notices) = pick_shared_rows(&requested, &stored, false);

    assert_eq!(rows, vec![shared("prod", "Stored.")]);
    assert_eq!(notices, Vec::<String>::new());
}

#[test]
fn owner_write_replaces_the_shared_rows() {
    let stored = settings(vec![shared("prod", "Old.")]);
    let requested = settings(vec![shared("prod", "New.")]);

    let (rows, notices) = pick_shared_rows(&requested, &stored, true);

    assert_eq!(rows, vec![shared("prod", "New.")]);
    assert_eq!(notices, Vec::<String>::new());
}

#[test]
fn non_owner_change_keeps_stored_rows_and_says_why() {
    let stored = settings(vec![shared("prod", "Old.")]);
    let requested = settings(vec![shared("prod", "New.")]);

    let (rows, notices) = pick_shared_rows(&requested, &stored, false);

    assert_eq!(rows, vec![shared("prod", "Old.")]);
    assert_eq!(notices, vec![SHARED_NOT_SAVED.to_string()]);
}

#[test]
fn omitted_shared_list_keeps_stored_rows_for_owner_and_non_owner() {
    let stored = settings(vec![shared("prod", "Stored.")]);
    let requested = settings(Vec::new());

    assert_eq!(pick_shared_rows(&requested, &stored, true), (vec![shared("prod", "Stored.")], Vec::new()));
    assert_eq!(pick_shared_rows(&requested, &stored, false), (vec![shared("prod", "Stored.")], Vec::new()));
}

#[tokio::test]
async fn auth_service_database_check_confirms_owner_with_the_service_key() {
    use axum::{http::HeaderMap, routing::post, Json, Router};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        let app = Router::new().route(
            "/v1/workspace-roles",
            post(|headers: HeaderMap, Json(body): Json<serde_json::Value>| async move {
                let key_ok = headers.get("x-auth-service-key").and_then(|value| value.to_str().ok())
                    == Some("registry-key");
                let role = if key_ok && body["user_id"] == "auth0|owner" { "owner" } else { "member" };
                Json(serde_json::json!({ "workspace_roles": { "ws-1": role } }))
            }),
        );
        axum::serve(listener, app).await.expect("serve");
    });
    let client = reqwest::Client::new();
    let url = format!("http://{address}");

    assert!(auth_service_confirms_owner(&client, &url, "registry-key", "auth0|owner", "ws-1").await.expect("owner"));
    assert!(!auth_service_confirms_owner(&client, &url, "registry-key", "auth0|member", "ws-1").await.expect("member"));
    assert!(auth_service_confirms_owner(&client, &url, "wrong-key", "auth0|owner", "ws-1").await.is_ok_and(|owner| !owner));
}
