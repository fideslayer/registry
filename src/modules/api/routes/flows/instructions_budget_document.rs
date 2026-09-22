//! Builds the render document and reads the trusted layout result back out.

use crate::modules::api::service::ApiError;

/// Embedded reference-font styles.
#[path = "instructions_budget_fonts.rs"]
mod fonts;

/// Produces a text-only document matching the web source preview layout.
pub(super) fn document(instructions: &str) -> Result<String, ApiError> {
    let escaped = instructions.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace("\r\n", "\n").replace('\r', "\n");
    Ok(include_str!("instructions_budget.html").replace("{{FONTS}}", fonts::stylesheet()?).replace("{{SOURCE}}", &escaped))
}

/// Reads only the trusted body's numeric result, not escaped instruction content.
pub(super) fn parse_rows(html: &str) -> Option<usize> {
    html.split_once("<body data-flow-rows=\"")?.1.split_once('"')?.0.parse().ok()
}
