//! Bundled, OFL-licensed reference fonts shared byte-for-byte with the web editor.

use std::{fmt::Write, path::PathBuf, sync::OnceLock};

use base64::{engine::general_purpose::STANDARD, Engine};

use crate::modules::api::service::ApiError;

/// Encodes the reference fonts once, then embeds them in each network-free document.
pub(super) fn stylesheet() -> Result<&'static str, ApiError> {
    /// Immutable stylesheet cache avoids repeated font reads and encoding per request.
    static CSS: OnceLock<Result<String, std::io::Error>> = OnceLock::new();
    CSS.get_or_init(load_stylesheet).as_ref().map(String::as_str).map_err(|error| {
        tracing::error!(%error, "Flow reference fonts are unavailable");
        ApiError::Configuration("Flow preview fonts are unavailable; retry without discarding your draft".to_string())
    })
}

/// Loads only operator-configured, bundled fonts, never caller-supplied files.
fn load_stylesheet() -> Result<String, std::io::Error> {
    let default = if cfg!(test) {
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/flow-fonts")
    } else {
        "/usr/local/share/flow-fonts"
    };
    let directory = std::env::var_os("FLOW_BUDGET_FONT_DIR")
        .map_or_else(|| PathBuf::from(default), PathBuf::from);
    let mut stylesheet = String::new();
    for (name, file) in [("Flow Sans", "sans.ttf"), ("Flow Hebrew", "hebrew.ttf"), ("Flow Devanagari", "devanagari.ttf"), ("Flow Emoji", "emoji.ttf")] {
        let bytes = std::fs::read(directory.join(file))?;
        write!(stylesheet, "@font-face{{font-family:'{name}';font-style:normal;font-weight:100 900;src:url(data:font/ttf;base64,{})}}", STANDARD.encode(bytes)).map_err(std::io::Error::other)?;
    }
    Ok(stylesheet)
}
