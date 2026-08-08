//! Generates the checked-in `OpenAPI` contract for Registry consumers.
//!
use std::{env, fs, path::PathBuf};

use registry::modules::api::routes::openapi::openapi_document;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_path = env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("openapi.json"), PathBuf::from);
    let contract = serde_json::to_string_pretty(&openapi_document())?;
    fs::write(output_path, format!("{contract}\n"))?;
    Ok(())
}
