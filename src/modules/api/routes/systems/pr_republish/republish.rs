//! Republishes the `validation` checks of a System's open pull requests after a gate setting changes.
use std::future::Future;
use std::sync::Arc;

use tracing::Instrument;

use super::system_github_repository::SystemGithubRepository;
use super::System;
use crate::modules::api::service::{github_app_auth::github_app_config, AppState};
use crate::shutdown::watched_task::watched;

#[path = "pulls.rs"]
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
    in_background(async move { pulls::republish(&state, &system_id, app).await });
}

/// True when two versions of one link give its repository different gate values. A new link counts,
/// because the open pull requests can have a check of the System that had the link before.
pub(crate) fn link_gate_changed(
    system: &System,
    before: Option<&SystemGithubRepository>,
    after: &SystemGithubRepository,
) -> bool {
    before.is_none_or(|link| {
        gate_changed(
            &link.effective_system(system.clone()),
            &after.effective_system(system.clone()),
        )
    })
}

/// Starts the republish of one repository when its link is new or gives other gate values. While
/// another System links the same repository, the publisher posts no check, as for a webhook.
/// `system` is the System of an existing link; a new link has no `before`, so it needs none and
/// counts as changed.
pub(crate) fn republish_link_after_change(
    state: &Arc<AppState>,
    system: Option<&System>,
    before: Option<&SystemGithubRepository>,
    after: &SystemGithubRepository,
) {
    if !system.is_none_or(|system| link_gate_changed(system, before, after)) {
        return;
    }
    let Some(app) = github_app_config() else {
        return;
    };
    let state = Arc::clone(state);
    let link = after.clone();
    in_background(async move { pulls::republish_repository(&state, &link, app).await });
}

/// Runs a republish on its own span, which records a failure.
fn in_background(work: impl Future<Output = Result<(), String>> + Send + 'static) {
    let span = tracing::info_span!(
        "republish_open_pulls",
        otel.status_code = tracing::field::Empty
    );
    let failure = span.clone();
    let task = async move {
        if let Err(error) = work.await {
            failure.record("otel.status_code", "ERROR");
            tracing::warn!(%error, "PR checks were not republished after a settings change");
        }
    };
    tokio::spawn(watched("PR check republish", task).instrument(span));
}
