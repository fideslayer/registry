//! Runs the isolated Chromium process and reads its trusted row count back.

use std::{process::Stdio, time::Duration};

use tokio::{process::Command, time::timeout};

use super::document::{document, parse_rows};
use super::{renderer_error, unavailable};
use crate::modules::api::service::ApiError;

/// Browser startup and layout deadline; total validation can take twenty-five seconds.
// shortcut: fixed 120 s under cfg(test) for parallel browser startup on loaded hosts, replace with a config value when tests need per-case deadlines
const RENDER_TIMEOUT: Duration = Duration::from_secs(if cfg!(test) { 120 } else { 15 });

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
        RENDER_TIMEOUT,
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
