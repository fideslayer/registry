//! Republishes the `validation` checks of a System's open pull requests after a gate setting changes.
use std::sync::Arc;

use tracing::Instrument;

use super::System;
use crate::modules::api::service::{github_app_auth::github_app_config, AppState};

#[path = "systems.pr_republish_pulls.rs"]
pub(crate) mod pulls;

/// True when the PR gate rule, approval scope or enforcement differs between two stored Systems.
pub(crate) fn gate_changed(before: &System, after: &System) -> bool {
    before.pr_gate_approval != after.pr_gate_approval
        || before.approval_scope != after.approval_scope
        || before.pr_gate_enforcement != after.pr_gate_enforcement
}

/// Starts the republish in the background when a gate setting changed and the App is on.
/// A GitHub failure is logged on the span and never reaches the caller.
pub(crate) fn republish_after_change(
    state: &Arc<AppState>,
    system_id: &str,
    before: &System,
    after: &System,
) {
    if !gate_changed(before, after) {
        return;
    }
    let Some(app) = github_app_config() else {
        return;
    };
    let state = Arc::clone(state);
    let system_id = system_id.to_string();
    let span = tracing::info_span!(
        "republish_open_pulls",
        otel.status_code = tracing::field::Empty
    );
    let failure = span.clone();
    let task = async move {
        if let Err(error) = pulls::republish(&state, &system_id, app).await {
            failure.record("otel.status_code", "ERROR");
            tracing::warn!(%error, "PR checks were not republished after a settings change");
        }
    };
    tokio::spawn(task.instrument(span));
}
