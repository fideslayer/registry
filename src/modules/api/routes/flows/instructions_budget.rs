//! Validates Flow source using Chromium layout, never estimated glyph widths.

use std::time::Duration;

use tokio::{sync::Semaphore, time::timeout};

use crate::modules::api::service::ApiError;

/// Document building and trusted-result parsing.
#[path = "instructions_budget_document.rs"]
mod document;

/// Isolated Chromium run that reads the visible row count back.
#[path = "instructions_budget_render.rs"]
mod render;
use render::render_rows;

/// Bounds concurrent isolated renderer processes across all write paths.
static RENDERERS: Semaphore = Semaphore::const_new(2);
/// Operational request ceiling, independent of the visible-line product policy.
const MAX_RENDER_BYTES: usize = 0x0001_0000;
/// Bounded queue wait, separate from browser execution time.
// shortcut: fixed 120 s under cfg(test) for queued renders on loaded hosts, replace with a config value when tests need per-case deadlines
const QUEUE_TIMEOUT: Duration = Duration::from_secs(if cfg!(test) { 120 } else { 10 });

/// Canonical visible-line budget for one Flow's instructions.
pub(crate) const VISIBLE_ROW_LIMIT: usize = 20;

/// Rejects new or changed instructions exceeding the canonical twenty-row preview.
///
/// Fails closed when Chromium is unavailable; caller input cannot supply a count.
/// The caller must authorize the write before invoking the renderer.
pub(crate) async fn validate_instructions(instructions: &str) -> Result<(), ApiError> {
    let rows = measure_instructions_rows(instructions).await?;
    if rows > VISIBLE_ROW_LIMIT {
        return Err(ApiError::BadRequest(format!(
            "flow_instructions_budget: {rows}/{VISIBLE_ROW_LIMIT} visible lines in the small-screen source preview, including blank lines. Keep one behavior and one outcome; use / references to reusable Flows"
        )));
    }
    Ok(())
}

/// Measures visible rows with Chromium; renderer and size failures stay errors.
pub(crate) async fn measure_instructions_rows(instructions: &str) -> Result<usize, ApiError> {
    if instructions.len() > MAX_RENDER_BYTES {
        return Err(ApiError::BadRequest(
            "Flow source is too large to render safely; split it into reusable Flows".to_string(),
        ));
    }
    let permit = timeout(QUEUE_TIMEOUT, RENDERERS.acquire())
        .await
        .map_err(|error| renderer_error(&error))?
        .map_err(|error| renderer_error(&error))?;
    let rows = render_rows(instructions).await?;
    drop(permit);
    Ok(rows)
}

/// Records operational failures without logging any caller instruction text.
fn renderer_error(error: &impl std::fmt::Display) -> ApiError {
    tracing::warn!(%error, "Flow layout renderer failed");
    unavailable()
}

/// Reports a service failure rather than blaming a valid user draft.
fn unavailable() -> ApiError {
    ApiError::Configuration(
        "Flow layout validation is unavailable; retry without discarding your draft".to_string(),
    )
}

#[cfg(test)]
#[path = "instructions_budget_tests.rs"]
mod tests;
