//! Lists under a scoped registry token: the token sees only its own Workspace's items, and a
//! token that fails verification still fails the whole list with `Unauthorized`.
use std::sync::Arc;

use axum::extract::{Query, State};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{json, Value};
use uuid::Uuid;

use super::*;
use crate::modules::api::clock::now_unix;

const ISSUER: &str = "https://auth.scoped-list-test.invalid";
const AUDIENCE: &str = "http://127.0.0.1:8787";
const KID: &str = "scoped-list-test-key";
const SUBJECT: &str = "auth0|member";
const CREATED: &str = "2026-08-10T00:00:00Z";

/// Creates a fresh Ed25519 key pair in PKCS#8 form.
fn new_key() -> Vec<u8> {
    Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
        .expect("key")
        .as_ref()
        .to_vec()
}

/// Signs a scoped registry token for `SUBJECT` in `workspace`, valid for `expires_in` seconds.
fn sign(pkcs8: &[u8], workspace: &str, audience: &str, expires_in: i64) -> String {
    let now = now_unix();
    let claims = json!({"iss": ISSUER, "aud": audience, "sub": SUBJECT,
        "workspace_id": workspace, "iat": now, "exp": now + expires_in});
    let mut header = Header::new(Algorithm::EdDSA);
    header.kid = Some(KID.to_string());
    encode(&header, &claims, &EncodingKey::from_ed_der(pkcs8)).expect("sign token")
}

/// Request headers that carry `token` as the bearer.
fn bearer(token: &str) -> axum::http::HeaderMap {
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {token}").parse().expect("header"),
    );
    headers
}

/// Serves the public key of `pkcs8` as a JWKS and points the scoped token settings at it.
async fn serve_jwks(pkcs8: &[u8]) {
    let pair = Ed25519KeyPair::from_pkcs8(pkcs8).expect("key");
    let jwks = json!({"keys": [{"kid": KID, "kty": "OKP", "crv": "Ed25519",
        "x": URL_SAFE_NO_PAD.encode(pair.public_key().as_ref())}]});
    let router = axum::Router::new().route(
        "/jwks.json",
        axum::routing::get(move || async move { axum::Json(jwks) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("jwks listener");
    let address = listener.local_addr().expect("jwks address");
    tokio::spawn(async move { axum::serve(listener, router).await.expect("jwks") });
    // Callers hold `process_state_guard()`, so these settings reach no other test under cargo test or nextest.
    std::env::set_var("REGISTRY_TOKEN_ISSUER", ISSUER);
    std::env::set_var(
        "REGISTRY_SCOPED_TOKEN_JWKS_URL",
        format!("http://{address}/jwks.json"),
    );
    std::env::set_var("API_BASE_URL", AUDIENCE);
}

/// Starts an Auth Service that allows only `SUBJECT` to act, and only in `workspace`.
async fn spawn_auth_service(workspace: &str) -> std::net::SocketAddr {
    let allowed = workspace.to_string();
    let router = axum::Router::new()
        .route(
            "/v1/service/workspace-actions/check",
            axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
                let allowed = allowed.clone();
                async move {
                    let allow =
                        body["subject_id"] == SUBJECT && body["workspace_id"] == allowed.as_str();
                    axum::Json(json!({ "allow": allow }))
                }
            }),
        )
        .route(
            "/v1/verify",
            axum::routing::post(|| async { axum::http::StatusCode::UNAUTHORIZED }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    tokio::spawn(async move { axum::serve(listener, router).await.expect("auth service") });
    address
}

/// Builds the state for `workspace`: a mocked Auth Service and the scoped token settings for `pkcs8`.
async fn state_for(workspace: &str, pkcs8: &[u8]) -> Arc<AppState> {
    let auth = spawn_auth_service(workspace).await;
    serve_jwks(pkcs8).await;
    let root = std::env::temp_dir().join(format!(
        "fideslayer-scoped-list-{}",
        Uuid::new_v4().simple()
    ));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: AUDIENCE.to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: format!("http://{auth}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    Arc::new(AppState::new(settings).expect("state"))
}

/// Seeds one System in `workspace` with one Flow and one Run of that Flow. Returns the Flow and Run ids.
fn seed_workspace(state: &AppState, workspace: &str) -> (String, String) {
    let system = Uuid::new_v4().to_string();
    let flow = format!("flow-{}", Uuid::new_v4().simple());
    let run = format!("run-{}", Uuid::new_v4().simple());
    let flow_data = format!(
        r#"{{"id":"{flow}","system_id":"{system}","name":"{flow}","created_at":"{CREATED}"}}"#
    );
    let run_data = format!(
        r#"{{"id":"{run}","flow_id":"{flow}","status":"running","created_at":"{CREATED}"}}"#
    );
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (($1::text)::uuid, $2, $3, $4)",
                &[&system, &flow, &workspace, &CREATED],
            )?;
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                &[&flow, &flow_data, &CREATED],
            )?;
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at) VALUES ($1, $2, $3, $4)",
                &[&run, &flow, &run_data, &CREATED],
            )?;
            Ok(())
        })
        .expect("seed workspace");
    (flow, run)
}

#[tokio::test(flavor = "multi_thread")]
async fn scoped_token_lists_only_items_of_its_own_workspace() {
    let _guard = crate::modules::api::service::scoped_registry_token::process_state_guard().await;
    let key = new_key();
    let own = format!("ws-own-{}", Uuid::new_v4().simple());
    let other = format!("ws-other-{}", Uuid::new_v4().simple());
    let state = state_for(&own, &key).await;
    let (own_flow, own_run) = seed_workspace(&state, &own);
    seed_workspace(&state, &other);
    let headers = bearer(&sign(&key, &own, AUDIENCE, 300));

    let (_, axum::Json(flows)) = list_flows(State(Arc::clone(&state)), headers.clone())
        .await
        .expect("flows list");
    let flow_ids: Vec<String> = flows.into_iter().map(|flow| flow.id).collect();
    assert_eq!(flow_ids, vec![own_flow]);

    let axum::Json(runs) = list_runs(
        State(Arc::clone(&state)),
        Query(ListRunsQuery {
            system_id: None,
            flow_id: None,
        }),
        headers,
    )
    .await
    .expect("runs list");
    let run_ids: Vec<String> = runs.into_iter().map(|run| run.id).collect();
    assert_eq!(run_ids, vec![own_run]);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_scoped_tokens_still_fail_the_list_with_unauthorized() {
    let _guard = crate::modules::api::service::scoped_registry_token::process_state_guard().await;
    let key = new_key();
    let own = format!("ws-own-{}", Uuid::new_v4().simple());
    let state = state_for(&own, &key).await;
    seed_workspace(&state, &own);
    let stranger = new_key();
    let cases = [
        ("bad signature", sign(&stranger, &own, AUDIENCE, 300)),
        (
            "wrong audience",
            sign(&key, &own, "https://other.test", 300),
        ),
        ("expired", sign(&key, &own, AUDIENCE, -120)),
    ];
    for (case, token) in cases {
        let headers = bearer(&token);
        let flows = list_flows(State(Arc::clone(&state)), headers.clone()).await;
        assert!(
            matches!(flows, Err(ApiError::Unauthorized)),
            "{case}: flows"
        );
        let runs = list_runs(
            State(Arc::clone(&state)),
            Query(ListRunsQuery {
                system_id: None,
                flow_id: None,
            }),
            headers,
        )
        .await;
        assert!(matches!(runs, Err(ApiError::Unauthorized)), "{case}: runs");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_scoped_tokens_fail_the_list_even_when_there_is_nothing_to_list() {
    let _guard = crate::modules::api::service::scoped_registry_token::process_state_guard().await;
    let key = new_key();
    let own = format!("ws-own-{}", Uuid::new_v4().simple());
    let state = state_for(&own, &key).await;
    let stranger = new_key();
    let cases = [
        ("bad signature", sign(&stranger, &own, AUDIENCE, 300)),
        (
            "wrong audience",
            sign(&key, &own, "https://other.test", 300),
        ),
        ("expired", sign(&key, &own, AUDIENCE, -120)),
    ];
    for (case, token) in cases {
        let headers = bearer(&token);
        let flows = list_flows(State(Arc::clone(&state)), headers.clone()).await;
        assert!(
            matches!(flows, Err(ApiError::Unauthorized)),
            "{case}: empty flows"
        );
        let runs = list_runs(
            State(Arc::clone(&state)),
            Query(ListRunsQuery {
                system_id: None,
                flow_id: None,
            }),
            headers,
        )
        .await;
        assert!(
            matches!(runs, Err(ApiError::Unauthorized)),
            "{case}: empty runs"
        );
    }
    let valid = bearer(&sign(&key, &own, AUDIENCE, 300));
    let (_, axum::Json(flows)) = list_flows(State(Arc::clone(&state)), valid)
        .await
        .expect("a valid token lists an empty database");
    assert!(flows.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn unknown_bearers_fail_the_list_even_when_there_is_nothing_to_list() {
    let _guard = crate::modules::api::service::scoped_registry_token::process_state_guard().await;
    let key = new_key();
    let state = state_for("ws-empty", &key).await;
    for (case, headers) in [
        ("garbage bearer", bearer("garbage")),
        ("no bearer", axum::http::HeaderMap::new()),
    ] {
        let flows = list_flows(State(Arc::clone(&state)), headers.clone()).await;
        assert!(
            matches!(flows, Err(ApiError::Unauthorized)),
            "{case}: flows"
        );
        let runs = list_runs(
            State(Arc::clone(&state)),
            Query(ListRunsQuery {
                system_id: None,
                flow_id: None,
            }),
            headers,
        )
        .await;
        assert!(matches!(runs, Err(ApiError::Unauthorized)), "{case}: runs");
    }
}
