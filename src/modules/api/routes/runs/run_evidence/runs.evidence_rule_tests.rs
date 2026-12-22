use serde_json::json;

use super::rule_covering;
use crate::modules::api::service::AppState;
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SYSTEM_ID};

/// Inserts a Flow of the System with the given tags.
fn flow(state: &AppState, id: &str, tags: &[&str]) {
    let data = json!({"id": id, "system_id": SYSTEM_ID, "name": id, "created_at": "2026-11-01T00:00:00Z", "tags": tags}).to_string();
    state.with_db(|db| {
        db.execute("INSERT INTO flows (id, data, created_at) VALUES ($1, $2, '2026-11-01')", &[&id, &data])?;
        Ok(())
    }).expect("flow");
}

fn rule(state: &AppState, kind: &str) {
    state.with_db(|db| {
        db.execute("INSERT INTO system_rules (system_id, rule_kind, area_kind, detail, created_at) VALUES ($1, 'evidence_rule', $2, 'd', 'now')", &[&SYSTEM_ID, &kind])?;
        Ok(())
    }).expect("rule");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rule_covers_only_the_tagged_flows_of_its_system() {
    let (state, _) = fixture().await;
    flow(&state, "mail", &["email"]);
    flow(&state, "plain", &[]);
    assert_eq!(state.with_db(|db| rule_covering(db, "mail")).unwrap(), None, "no rule yet");
    rule(&state, "email");
    assert_eq!(state.with_db(|db| rule_covering(db, "mail")).unwrap().as_deref(), Some("email"));
    assert_eq!(state.with_db(|db| rule_covering(db, "plain")).unwrap(), None);
    assert_eq!(state.with_db(|db| rule_covering(db, "missing")).unwrap(), None);
}
