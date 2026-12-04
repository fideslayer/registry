use std::path::{Component, Path, PathBuf};

use crate::modules::api::service::ApiError;

/// Returns an artifact path only when it remains relative to the configured root.
pub(crate) fn safe_relative_artifact_path(path: &str) -> Result<PathBuf, ApiError> {
    let mut relative = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(value) => relative.push(value),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ApiError::BadRequest(
                    "artifact path must stay inside the artifacts directory".to_string(),
                ));
            }
        }
    }
    Ok(relative)
}
