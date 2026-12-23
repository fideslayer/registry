use super::{AppState, ListRunsQuery};
use std::sync::Arc;

use super::{auth_test_support, list_runs, ALLOWED_SYSTEM, DENIED_SYSTEM};

pub(super) fn seed_visibility_fixture(state: &AppState) {
    let mut db = state.lock_db().expect("db");
    tokio::task::block_in_place(|| {
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES
             (($1::text)::uuid, $2, $3, $4), (($5::text)::uuid, $6, $7, $8)",
            &[
                &ALLOWED_SYSTEM,
                &"Checkout",
                &"workspace-main",
                &"2026-08-10T00:00:00Z",
                &DENIED_SYSTEM,
                &"Billing",
                &"workspace-main",
                &"2026-08-10T00:00:00Z",
            ],
        )
    })
    .expect("systems");

    let checkout_flow_data = format!(
        r#"{{"id":"flow-checkout","system_id":"{ALLOWED_SYSTEM}","name":"Checkout","created_at":"2026-08-10T00:00:00Z"}}"#
    );
    let billing_flow_data = format!(
        r#"{{"id":"flow-billing","system_id":"{DENIED_SYSTEM}","name":"Billing","created_at":"2026-08-10T00:00:00Z"}}"#
    );
    tokio::task::block_in_place(|| {
        db.execute(
            "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3), ($4, $5, $6)",
            &[
                &"flow-checkout",
                &checkout_flow_data,
                &"2026-08-10T00:00:00Z",
                &"flow-billing",
                &billing_flow_data,
                &"2026-08-10T00:00:00Z",
            ],
        )
    })
    .expect("flows");

    tokio::task::block_in_place(|| {
        db.execute(
            "INSERT INTO runs (id, flow_id, data, created_at) VALUES
             ($1, $2, $3, $4), ($5, $6, $7, $8), ($9, $10, $11, $12)",
            &[
                &"run-checkout",
                &"flow-checkout",
                &r#"{"id":"run-checkout","flow_id":"flow-checkout","status":"running","created_at":"2026-08-10T00:00:00Z"}"#,
                &"2026-08-10T00:00:00Z",
                &"run-billing",
                &"flow-billing",
                &r#"{"id":"run-billing","flow_id":"flow-billing","status":"running","created_at":"2026-08-10T00:00:00Z"}"#,
                &"2026-08-10T00:00:00Z",
                &"run-orphan",
                // Preserve a legacy orphaned JSON reference without violating the relational FK.
                &"flow-checkout",
                &r#"{"id":"run-orphan","flow_id":"flow-missing","status":"running","created_at":"2026-08-10T00:00:00Z"}"#,
                &"2026-08-10T00:00:00Z",
            ],
        )
    })
    .expect("runs");
}

pub(super) async fn run_ids(
    state: &Arc<AppState>,
    system_id: Option<&str>,
    flow_id: Option<&str>,
) -> Vec<String> {
    let query = ListRunsQuery {
        system_id: system_id.map(str::to_string),
        flow_id: flow_id.map(str::to_string),
    };
    list_runs(
        axum::extract::State(Arc::clone(state)),
        axum::extract::Query(query),
        auth_test_support::auth_headers("viewer-token"),
    )
    .await
    .expect("authorized runs")
    .0
    .into_iter()
    .map(|run| run.id)
    .collect()
}
