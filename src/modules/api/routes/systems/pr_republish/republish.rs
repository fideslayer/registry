//! Republishes the `validation` checks of a System's open pull requests after a gate setting changes.
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use tracing::Instrument;

use super::system_github_repository::SystemGithubRepository;
use super::System;
use crate::modules::api::service::{github_app_auth::github_app_config, AppState};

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
    let key = format!("system:{system_id}");
    in_background(key, move || {
        let state = Arc::clone(&state);
        let system_id = system_id.clone();
        async move { pulls::republish(&state, &system_id, app).await }
    });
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
    let key = format!("link:{}:{}", link.system_id, link.repository_id);
    in_background(key, move || {
        let state = Arc::clone(&state);
        let link = link.clone();
        async move { pulls::republish_repository(&state, &link, app).await }
    });
}

/// Republishes that are in flight, by key. A key maps to true when another run was asked for while
/// the current one ran, so repeated edits queue at most one more run.
#[derive(Default)]
struct Runs(HashMap<String, bool>);

impl Runs {
    /// Asks for a run of `key`. True when the caller starts it; otherwise a run is in flight and
    /// this request only queues one more.
    fn request(&mut self, key: &str) -> bool {
        if let Some(again) = self.0.get_mut(key) {
            *again = true;
            return false;
        }
        self.0.insert(key.to_string(), false);
        true
    }

    /// Ends a run of `key`. True when another run was asked for meanwhile, so the caller runs
    /// again; otherwise the key is free.
    fn finish(&mut self, key: &str) -> bool {
        match self.0.get_mut(key) {
            Some(again) if *again => {
                *again = false;
                true
            }
            _ => {
                self.0.remove(key);
                false
            }
        }
    }
}

/// The republishes in flight, shared by every request of the process.
fn runs() -> MutexGuard<'static, Runs> {
    static RUNS: OnceLock<Mutex<Runs>> = OnceLock::new();
    RUNS.get_or_init(|| Mutex::new(Runs::default()))
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Runs a republish for `key` on its own span, which records a failure. A request for a key that
/// already runs does not start a second task: the running task runs `work` once more after it ends,
/// so the latest settings are published without a task per edit.
fn in_background<F, Fut>(key: String, work: F)
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = Result<(), String>> + Send + 'static,
{
    if !runs().request(&key) {
        return;
    }
    let span = tracing::info_span!(
        "republish_open_pulls",
        otel.status_code = tracing::field::Empty
    );
    let failure = span.clone();
    let task = async move {
        loop {
            if let Err(error) = work().await {
                failure.record("otel.status_code", "ERROR");
                tracing::warn!(%error, "PR checks were not republished after a settings change");
            }
            if !runs().finish(&key) {
                break;
            }
        }
    };
    tokio::spawn(task.instrument(span));
}

#[cfg(test)]
mod runs_tests {
    use super::Runs;

    #[test]
    fn requests_during_a_run_queue_one_more_run_and_no_more() {
        let mut runs = Runs::default();
        assert!(runs.request("system:a"), "the first request starts a run");
        assert!(!runs.request("system:a"), "a request during the run does not start another");
        assert!(!runs.request("system:a"), "many requests still queue one run");
        assert!(runs.finish("system:a"), "the queued run follows the first");
        assert!(!runs.finish("system:a"), "then the key is free");
        assert!(runs.request("system:a"), "a later request starts a run again");
    }

    #[test]
    fn keys_do_not_wait_for_each_other() {
        let mut runs = Runs::default();
        assert!(runs.request("system:a"));
        assert!(runs.request("link:a:1"));
        assert!(!runs.finish("system:a"));
        assert!(runs.request("system:a"));
    }
}
