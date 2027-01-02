use std::sync::Arc;

use axum::Router;

use super::{
    artifacts, client_auth_diagnostics, client_telemetry, flows, reports, run_suites, runs,
    settings, systems, token_attribute_profile, workspaces,
};
use crate::modules::api::service::{github_app_webhook, AppState};

/// Builds the canonical versioned product API routes.
pub(super) fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .merge(client_auth_diagnostics::router().with_state::<Arc<AppState>>(()))
        .merge(client_auth_diagnostics::attributed_router())
        .merge(client_telemetry::router())
        .merge(artifacts::signed_router())
        .merge(flows::router())
        .merge(github_app_webhook::router())
        .merge(reports::router())
        .merge(runs::router())
        .merge(settings::router())
        .merge(workspaces::router())
        .merge(systems::router())
        .merge(token_attribute_profile::router())
        .merge(run_suites::router())
}
