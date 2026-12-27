//! Runs the isolated Chromium process and reads its trusted row count back.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use tokio::{process::Command, time::timeout};

use super::document::{document, parse_rows};
use super::{renderer_error, unavailable};
use crate::modules::api::service::ApiError;

/// The Docker image's browser wrapper, installed by the production and gate images.
const DOCKER_WRAPPER: &str = "/usr/local/bin/flow-budget-browser";

/// Picks the isolated browser: the explicitly configured path, then the Docker wrapper.
/// A browser found on PATH or in an application folder runs without the wrapper's isolation,
/// and the rendered document holds private flow instructions, so it is never chosen here.
/// Hosts without either choice fail closed. scripts/setup.sh turns a local browser into an
/// explicit `FLOW_BUDGET_CHROMIUM` for developer and CI test runs.
pub(super) fn browser_path(configured: Option<OsString>, is_file: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    if let Some(configured) = configured.filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(configured));
    }
    let wrapper = PathBuf::from(DOCKER_WRAPPER);
    is_file(&wrapper).then_some(wrapper)
}

/// Resolves the isolated browser from the environment; `None` means fail closed.
fn browser_executable() -> Option<PathBuf> {
    browser_path(std::env::var_os("FLOW_BUDGET_CHROMIUM"), Path::is_file)
}

/// Browser startup and layout deadline for one render; total validation can take twenty-five seconds.
/// `FLOW_BUDGET_RENDER_TIMEOUT_SECS` overrides the default of 120 s in unit tests and 15 s otherwise, in every build.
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
    let Some(executable) = browser_executable() else {
        tracing::error!("no isolated Chromium configured; set FLOW_BUDGET_CHROMIUM or install the Docker wrapper");
        return Err(unavailable());
    };
    let profile = std::env::temp_dir().join(format!("flow-layout-{}", uuid::Uuid::new_v4()));
    // The isolated browser creates this fresh profile with its own effective uid.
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
