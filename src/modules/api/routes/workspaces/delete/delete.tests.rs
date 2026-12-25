use uuid::Uuid;

use super::delete_store::{delete_workspace_rows, suites_in_systems, suites_naming_flows, FLOWS};
use crate::modules::api::service::AppState;
use crate::modules::api::service_tests::pr_validations_test_support::fixture;

/// Row counts of one seeded Workspace, from every table that can hold its rows. `$1` is the
/// Workspace id, `$2` the System id and `$3` the id prefix of the seeded rows.
const COUNTS: [&str; 21] = [
    "SELECT COUNT(*) FROM systems WHERE workspace_id = $1",
    "SELECT COUNT(*) FROM environments WHERE system_id::text = $2",
    "SELECT COUNT(*) FROM system_members WHERE system_id::text = $2",
    "SELECT COUNT(*) FROM system_github_repositories WHERE system_id::text = $2",
    "SELECT COUNT(*) FROM reports WHERE system_id::text = $2",
    "SELECT COUNT(*) FROM flows WHERE id LIKE $3",
    "SELECT COUNT(*) FROM flow_evidence_requirements WHERE flow_id LIKE $3",
    "SELECT COUNT(*) FROM runs WHERE id LIKE $3",
    "SELECT COUNT(*) FROM run_plans WHERE run_id LIKE $3",
    "SELECT COUNT(*) FROM run_artifacts WHERE run_id LIKE $3",
    "SELECT COUNT(*) FROM entity_versions WHERE entity_id LIKE $3",
    "SELECT COUNT(*) FROM action_origins WHERE record_id LIKE $3",
    "SELECT COUNT(*) FROM run_suites WHERE id LIKE $3",
    "SELECT COUNT(*) FROM miss_reports WHERE system_id = $2",
    "SELECT COUNT(*) FROM system_rules WHERE system_id = $2",
    "SELECT COUNT(*) FROM pr_not_applicable_records WHERE system_id = $2",
    "SELECT COUNT(*) FROM workspace_import_plans WHERE workspace_id = $1",
    "SELECT COUNT(*) FROM shared_environments WHERE workspace_id = $1",
    "SELECT COUNT(*) FROM workspace_validation_settings WHERE workspace_id = $1",
    "SELECT COUNT(*) FROM runs WHERE id LIKE $3 AND deleted_at IS NOT NULL",
    "SELECT COUNT(*) FROM systems WHERE workspace_id = $1 AND deleted_at IS NOT NULL",
];

/// One seeded Workspace: its id, its System and the id prefix of its other rows.
struct Seeded {
    workspace: String,
    system: Uuid,
    prefix: String,
}

impl Seeded {
    /// Counts per table; a whole Workspace is gone when every count is zero.
    fn counts(&self, state: &AppState) -> Vec<i64> {
        let like = format!("{}%", self.prefix);
        let system = self.system.to_string();
        state
            .with_db(|db| {
                COUNTS
                    .iter()
                    .map(|base| {
                        let sql = &format!("{base} AND $1::text IS NOT NULL AND $2::text IS NOT NULL AND $3::text IS NOT NULL");
                        let row = db.query_one(sql.as_str(), &[&self.workspace, &system, &like])?;
                        Ok(row.get::<_, i64>(0))
                    })
                    .collect()
            })
            .expect("counts")
    }
}

/// Seeds one row in every table that holds Workspace data, plus a soft-deleted System and Run.
fn seed(state: &AppState, workspace: &str) -> Seeded {
    let seeded = Seeded {
        workspace: workspace.to_string(),
        system: Uuid::new_v4(),
        prefix: format!("{workspace}-{}", Uuid::new_v4().simple()),
    };
    let (system, prefix) = (seeded.system, seeded.prefix.clone());
    let system_text = system.to_string();
    let other = Uuid::new_v4();
    let flow = format!("{prefix}-flow");
    let run = format!("{prefix}-run");
    let report = format!("{prefix}-report");
    let flow_json = serde_json::json!({"id": flow, "system_id": system_text}).to_string();
    let suite_in_system = serde_json::json!({"id": format!("{prefix}-suite-a"),
        "environment": {"system_id": system_text, "key": "proof"}, "flow_ids": [], "run_ids": []}).to_string();
    let suite_shared = serde_json::json!({"id": format!("{prefix}-suite-b"),
        "environment": {"system_id": null, "key": "proof"}, "flow_ids": [flow], "run_ids": [run]}).to_string();
    state
        .with_db(|db| {
            let mut tx = db.transaction()?;
            tx.execute("INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, 'Live', $2, 'now')", &[&system, &workspace])?;
            tx.execute("INSERT INTO systems (id, name, workspace_id, created_at, deleted_at) VALUES ($1, 'Gone', $2, 'now', 'then')", &[&other, &workspace])?;
            tx.execute("INSERT INTO environments (system_id, environment_key, name, initial_prompt, created_at) VALUES ($1, 'proof', 'proof', 'p', 'now')", &[&system])?;
            tx.execute("INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, 'user', '\"owner\"', 'now')", &[&system])?;
            tx.execute("INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) VALUES ($1, '1', 'o/n', 'now')", &[&system])?;
            tx.execute("INSERT INTO reports (id, system_id, data, created_at, updated_at) VALUES ($1, $2, '{}', 'now', 'now')", &[&report, &system])?;
            tx.execute("INSERT INTO flows (id, data, created_at) VALUES ($1, $2, 'now')", &[&flow, &flow_json])?;
            tx.execute("INSERT INTO flow_evidence_requirements (flow_id, step_key, kind) VALUES ($1, 'step', 'text')", &[&flow])?;
            tx.execute("INSERT INTO runs (id, flow_id, data, created_at) VALUES ($1, $2, '{}', 'now')", &[&run, &flow])?;
            tx.execute("INSERT INTO runs (id, flow_id, data, created_at, deleted_at) VALUES ($1, $2, '{}', 'now', 'then')", &[&format!("{prefix}-run-gone"), &flow])?;
            tx.execute("INSERT INTO run_plans (run_id, plan, updated_at) VALUES ($1, '{}', 'now')", &[&run])?;
            tx.execute("INSERT INTO run_artifacts (id, run_id, kind, name, content_type, size_bytes, path, created_at) VALUES ($1, $2, 'screenshot', 'shot.png', 'image/png', 3, $3, 'now')", &[&format!("{prefix}-artifact"), &run, &format!("{prefix}/shot.png")])?;
            tx.execute("INSERT INTO entity_versions (id, entity_type, entity_id, version, data, created_at) VALUES ($1, 'flow', $2, 1, '{}', 'now')", &[&Uuid::new_v4(), &flow])?;
            tx.execute("INSERT INTO entity_versions (id, entity_type, entity_id, version, data, created_at) VALUES ($1, 'report', $2, 1, '{}', 'now')", &[&Uuid::new_v4(), &report])?;
            for (kind, id) in [("run", &run), ("run_review", &run), ("report", &report)] {
                tx.execute("INSERT INTO action_origins (record_type, record_id, subject, created_at) VALUES ($1, $2, 'user', 'now')", &[&kind, id])?;
            }
            tx.execute("INSERT INTO run_suites (id, data, created_at) VALUES ($1, $2, 'now')", &[&format!("{prefix}-suite-a"), &suite_in_system])?;
            tx.execute("INSERT INTO run_suites (id, data, created_at) VALUES ($1, $2, 'now')", &[&format!("{prefix}-suite-b"), &suite_shared])?;
            tx.execute("INSERT INTO miss_reports (id, system_id, data, created_at) VALUES ($1, $2, '{}', 'now')", &[&format!("{prefix}-miss"), &system_text])?;
            tx.execute("INSERT INTO system_rules (system_id, rule_kind, area_kind, detail, created_at) VALUES ($1, 'k', 'a', 'd', 'now')", &[&system_text])?;
            tx.execute("INSERT INTO pr_not_applicable_records (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) VALUES ($1, 1, 'sha', $2, 'r', 'u', 'now')", &[&prefix, &system_text])?;
            tx.execute("INSERT INTO workspace_import_plans (id, workspace_id, document, fingerprint, status) VALUES ($1, $2, '{}'::jsonb, 'f', 'pending')", &[&Uuid::new_v4(), &workspace])?;
            tx.execute("INSERT INTO shared_environments (workspace_id, environment_key, initial_prompt, created_at) VALUES ($1, 'proof', 'p', 'now')", &[&workspace])?;
            tx.execute("INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) VALUES ($1, FALSE, 'u', 'now')", &[&workspace])?;
            tx.commit()?;
            Ok(())
        })
        .expect("seed");
    seeded
}

#[tokio::test(flavor = "multi_thread")]
async fn deleting_a_workspace_removes_every_row_of_it_and_keeps_the_others() {
    let (state, _) = fixture().await;
    let doomed = seed(&state, &format!("ws-doomed-{}", Uuid::new_v4().simple()));
    let kept = seed(&state, &format!("ws-kept-{}", Uuid::new_v4().simple()));
    let before = kept.counts(&state);
    assert!(doomed.counts(&state).iter().all(|count| *count > 0), "every table is seeded");
    let removed = state.with_db(|db| delete_workspace_rows(db, &doomed.workspace)).expect("delete");
    assert!(removed > 20, "removed {removed}");
    assert!(doomed.counts(&state).iter().all(|count| *count == 0));
    assert_eq!(kept.counts(&state), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_suite_naming_one_of_the_workspace_flows_later_in_its_list_is_deleted() {
    let (state, _) = fixture().await;
    let doomed = seed(&state, &format!("ws-later-{}", Uuid::new_v4().simple()));
    let suite = format!("{}-suite-later", doomed.prefix);
    let data = serde_json::json!({"id": suite, "environment": {"system_id": null, "key": "proof"},
        "flow_ids": ["flow-of-another-workspace", format!("{}-flow", doomed.prefix)], "run_ids": []})
    .to_string();
    state
        .with_db(|db| {
            db.execute("INSERT INTO run_suites (id, data, created_at) VALUES ($1, $2, 'now')", &[&suite, &data])?;
            Ok(())
        })
        .expect("insert suite");
    state.with_db(|db| delete_workspace_rows(db, &doomed.workspace)).expect("delete");
    let left: i64 = state
        .with_db(|db| Ok(db.query_one("SELECT COUNT(*) FROM run_suites WHERE id = $1", &[&suite])?.get(0)))
        .expect("count");
    assert_eq!(left, 0, "a suite that names a deleted Flow is removed with it");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_workspace_delete_indexes_exist_after_migrations() {
    let (state, _) = fixture().await;
    let count: i64 = state
        .with_db(|db| {
            Ok(db
                .query_one(
                    "SELECT COUNT(*) FROM pg_indexes WHERE indexname IN \
                     ('flows_system_id_idx', 'runs_flow_id_idx', 'run_suites_environment_system_idx', 'run_suites_flow_ids_idx')",
                    &[],
                )?
                .get(0))
        })
        .expect("index count");
    assert_eq!(count, 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_workspace_delete_lookups_use_their_indexes_when_sequential_scans_are_off() {
    let (state, _) = fixture().await;
    let workspace = format!("ws-plan-{}", Uuid::new_v4().simple());
    let plans = [
        ("flows_system_id_idx", FLOWS.to_string()),
        ("run_suites_environment_system_idx", suites_in_systems()),
        ("run_suites_flow_ids_idx", suites_naming_flows()),
    ];
    state
        .with_db(|db| {
            let mut tx = db.transaction()?;
            tx.batch_execute("SET LOCAL enable_seqscan = off")?;
            for (index, sql) in &plans {
                let rows = tx.query(&format!("EXPLAIN {sql}"), &[&workspace])?;
                let plan = rows.iter().map(|row| row.get::<_, String>(0)).collect::<Vec<_>>().join("\n");
                assert!(plan.contains(index), "{index} is unused:\n{plan}");
            }
            Ok(())
        })
        .expect("query plans");
}

#[tokio::test(flavor = "multi_thread")]
async fn deleting_a_workspace_twice_or_one_without_rows_is_safe() {
    let (state, _) = fixture().await;
    let doomed = seed(&state, &format!("ws-twice-{}", Uuid::new_v4().simple()));
    state.with_db(|db| delete_workspace_rows(db, &doomed.workspace)).expect("first");
    let again = state.with_db(|db| delete_workspace_rows(db, &doomed.workspace)).expect("retry");
    assert_eq!(again, 0);
    let unknown = state.with_db(|db| delete_workspace_rows(db, "ws-never-existed")).expect("unknown");
    assert_eq!(unknown, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_route_refuses_a_bearer_that_is_not_a_scoped_registry_token() {
    let (state, base) = fixture().await;
    let doomed = seed(&state, &format!("ws-route-{}", Uuid::new_v4().simple()));
    let before = doomed.counts(&state);
    let url = format!("{base}/workspaces/{}", doomed.workspace);
    let client = reqwest::Client::new();
    let user = client.delete(&url).bearer_auth("allowed").send().await.expect("response");
    assert_eq!(user.status(), reqwest::StatusCode::UNAUTHORIZED);
    let anonymous = client.delete(&url).send().await.expect("response");
    assert_eq!(anonymous.status(), reqwest::StatusCode::UNAUTHORIZED);
    assert_eq!(doomed.counts(&state), before);
}

const ISSUER: &str = "https://auth.delete-test.invalid";
const KID: &str = "delete-test-key";

/// Signs a scoped registry token of `subject` for `workspace`, the way Auth Service does.
fn scoped_token(pkcs8: &[u8], subject: &str, workspace: &str) -> String {
    let now = crate::modules::api::clock::now_unix();
    let claims = serde_json::json!({"iss": ISSUER, "aud": "http://127.0.0.1:8787", "sub": subject,
        "workspace_id": workspace, "iat": now, "exp": now + 300});
    let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::EdDSA);
    header.kid = Some(KID.to_string());
    jsonwebtoken::encode(&header, &claims, &jsonwebtoken::EncodingKey::from_ed_der(pkcs8)).expect("sign")
}

/// Serves the public key of `pkcs8` as a JWKS and points the scoped token settings at it.
async fn serve_jwks(pkcs8: &[u8]) {
    use base64::Engine;
    use ring::signature::KeyPair;
    let pair = ring::signature::Ed25519KeyPair::from_pkcs8(pkcs8).expect("key");
    let jwks = serde_json::json!({"keys": [{"kid": KID, "kty": "OKP", "crv": "Ed25519",
        "x": base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(pair.public_key().as_ref())}]});
    let router = axum::Router::new().route("/jwks.json", axum::routing::get(move || async move { axum::Json(jwks) }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("jwks listener");
    let address = listener.local_addr().expect("jwks address");
    tokio::spawn(async move { axum::serve(listener, router).await.expect("jwks") });
    // Callers hold `process_state_guard()`, so these settings reach no other test under cargo test or nextest.
    std::env::set_var("REGISTRY_TOKEN_ISSUER", ISSUER);
    std::env::set_var("REGISTRY_SCOPED_TOKEN_JWKS_URL", format!("http://{address}/jwks.json"));
    std::env::set_var("API_BASE_URL", "http://127.0.0.1:8787");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_scoped_token_deletes_only_when_auth_service_allows_the_delete_action() {
    use ring::rand::SystemRandom;
    let _guard = crate::modules::api::service::scoped_registry_token::process_state_guard().await;
    let pkcs8 = ring::signature::Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("key").as_ref().to_vec();
    serve_jwks(&pkcs8).await;
    let (state, base) = fixture().await;
    let doomed = seed(&state, &format!("ws-scoped-{}", Uuid::new_v4().simple()));
    let before = doomed.counts(&state);
    let url = format!("{base}/workspaces/{}", doomed.workspace);
    let client = reqwest::Client::new();
    let delete = |token: String| client.delete(&url).bearer_auth(token).send();

    let member = delete(scoped_token(&pkcs8, "auth0|member", &doomed.workspace)).await.expect("response");
    assert_eq!(member.status(), reqwest::StatusCode::FORBIDDEN, "Auth Service denies delete");
    assert_eq!(doomed.counts(&state), before, "a denied delete removes no row");

    let elsewhere = delete(scoped_token(&pkcs8, "auth0|owner", "ws-other")).await.expect("response");
    assert_eq!(elsewhere.status(), reqwest::StatusCode::UNAUTHORIZED, "token of another Workspace");
    assert_eq!(doomed.counts(&state), before);

    let owner = delete(scoped_token(&pkcs8, "auth0|owner", &doomed.workspace)).await.expect("response");
    assert_eq!(owner.status(), reqwest::StatusCode::NO_CONTENT);
    assert!(doomed.counts(&state).iter().all(|count| *count == 0));
}
