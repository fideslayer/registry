//! Validates Flow source using Chromium layout, never estimated glyph widths.

use std::{process::Stdio, time::Duration};

use tokio::{process::Command, sync::Semaphore, time::timeout};

use crate::modules::api::service::ApiError;

/// Embedded reference-font styles.
#[path = "instructions_budget_fonts.rs"]
mod fonts;

/// Bounds concurrent isolated renderer processes across all write paths.
static RENDERERS: Semaphore = Semaphore::const_new(2);
/// Operational request ceiling, independent of the visible-line product policy.
const MAX_RENDER_BYTES: usize = 0x0001_0000;
/// Bounded queue wait, separate from browser execution time.
const QUEUE_TIMEOUT: Duration = Duration::from_secs(10);
/// Browser startup and layout deadline; total validation can take twenty-five seconds.
const RENDER_TIMEOUT: Duration = Duration::from_secs(15);

/// Rejects new or changed instructions exceeding the canonical twenty-row preview.
///
/// Fails closed when Chromium is unavailable; caller input cannot supply a count.
/// The caller must authorize the write before invoking the renderer.
pub(crate) async fn validate_instructions(instructions: &str) -> Result<(), ApiError> {
    if instructions.len() > MAX_RENDER_BYTES {
        return Err(ApiError::BadRequest("Flow source is too large to render safely; split it into reusable Flows".to_string()));
    }
    let permit = timeout(QUEUE_TIMEOUT, RENDERERS.acquire())
        .await
        .map_err(|error| renderer_error(&error))?
        .map_err(|error| renderer_error(&error))?;
    let rows = render_rows(instructions).await?;
    drop(permit);
    if rows > 20 {
        return Err(ApiError::BadRequest(format!(
            "flow_instructions_budget: {rows}/20 visible lines in the small-screen source preview, including blank lines. Keep one behavior and one outcome; use / references to reusable Flows"
        )));
    }
    Ok(())
}

/// Runs a fresh browser profile with inert escaped source and no external resources.
async fn render_rows(instructions: &str) -> Result<usize, ApiError> {
    let profile = std::env::temp_dir().join(format!("flow-layout-{}", uuid::Uuid::new_v4()));
    // The isolated browser creates this fresh profile with its own effective uid.
    let executable = std::env::var("FLOW_BUDGET_CHROMIUM")
        .unwrap_or_else(|_| "/usr/local/bin/flow-budget-browser".to_string());
    let html = document(instructions)?;
    let source = profile.with_extension("html");
    tokio::fs::write(&source, html).await?;
    let url = url::Url::from_file_path(&source).map_err(|()| unavailable())?;
    let output = timeout(RENDER_TIMEOUT, Command::new(executable)
        .args(["--headless", "--disable-gpu", "--no-first-run", "--no-default-browser-check", "--disable-background-networking", "--disable-component-update", "--disable-sync", "--window-size=360,800", "--virtual-time-budget=5000", "--dump-dom"])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(url.as_str())
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output()).await;
    // This is only the newly created per-call profile, never a personal browser.
    tokio::fs::remove_file(&source).await?;
    if profile.exists() {
        tokio::fs::remove_dir_all(&profile).await?;
    }
    let output = output.map_err(|error| renderer_error(&error))?.map_err(|error| renderer_error(&error))?;
    if !output.status.success() {
        return Err(unavailable());
    }
    let stdout = String::from_utf8(output.stdout).map_err(|error| renderer_error(&error))?;
    parse_rows(&stdout).ok_or_else(unavailable)
}

/// Produces a text-only document matching the web source preview layout.
fn document(instructions: &str) -> Result<String, ApiError> {
    let escaped = instructions.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace("\r\n", "\n").replace('\r', "\n");
    Ok(include_str!("instructions_budget.html").replace("{{FONTS}}", fonts::stylesheet()?).replace("{{SOURCE}}", &escaped))
}

/// Reads only the trusted body's numeric result, not escaped instruction content.
fn parse_rows(html: &str) -> Option<usize> {
    html.split_once("<body data-flow-rows=\"")?.1.split_once('"')?.0.parse().ok()
}

/// Records operational failures without logging any caller instruction text.
fn renderer_error(error: &impl std::fmt::Display) -> ApiError {
    tracing::warn!(%error, "Flow layout renderer failed");
    unavailable()
}

/// Reports a service failure rather than blaming a valid user draft.
fn unavailable() -> ApiError {
    ApiError::Configuration("Flow layout validation is unavailable; retry without discarding your draft".to_string())
}

#[cfg(test)]
#[path = "instructions_budget_tests.rs"]
mod tests;
