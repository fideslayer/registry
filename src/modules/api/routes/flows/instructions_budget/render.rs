//! Runs the isolated Chromium process and reads its trusted row count back.

use std::{process::Stdio, time::Duration};

use tokio::{process::Command, time::timeout};

use super::document::{document, parse_rows};
use super::{renderer_error, unavailable};
use crate::modules::api::service::ApiError;

/// Browser startup and layout deadline; total validation can take twenty-five seconds.
/// `FLOW_BUDGET_RENDER_TIMEOUT_SECS` overrides the default of 120 s under test and 15 s otherwise.
fn render_timeout() -> Duration {
    render_timeout_from(std::env::var("FLOW_BUDGET_RENDER_TIMEOUT_SECS").ok().as_deref())
}

/// Parses whole seconds; a missing, empty, zero or invalid value keeps the default.
pub(super) fn render_timeout_from(value: Option<&str>) -> Duration {
    let default = Duration::from_secs(if cfg!(test) { 120 } else { 15 });
    value
        .and_then(|text| text.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .map_or(default, Duration::from_secs)
}

/// Runs a fresh browser profile with inert escaped source and no external resources.
pub(super) async fn render_rows(instructions: &str) -> Result<usize, ApiError> {
    let profile = std::env::temp_dir().join(format!("flow-layout-{}", uuid::Uuid::new_v4()));
    // The isolated browser creates this fresh profile with its own effective uid.
    let executable = std::env::var("FLOW_BUDGET_CHROMIUM")
        .unwrap_or_else(|_| "/usr/local/bin/flow-budget-browser".to_string());
    let html = document(instructions)?;
    let source = profile.with_extension("html");
    tokio::fs::write(&source, html).await?;
    let url = url::Url::from_file_path(&source).map_err(|()| unavailable())?;
    let output = timeout(
        render_timeout(),
        Command::new(executable)
            .args([
                "--headless",
                "--disable-gpu",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-sync",
                "--window-size=360,800",
                "--virtual-time-budget=5000",
                "--dump-dom",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(url.as_str())
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await;
    // This is only the newly created per-call profile, never a personal browser.
    tokio::fs::remove_file(&source).await?;
    if profile.exists() {
        tokio::fs::remove_dir_all(&profile).await?;
    }
    let output = output
        .map_err(|error| renderer_error(&error))?
        .map_err(|error| renderer_error(&error))?;
    if !output.status.success() {
        return Err(unavailable());
    }
    let stdout = String::from_utf8(output.stdout).map_err(|error| renderer_error(&error))?;
    parse_rows(&stdout).ok_or_else(unavailable)
}
