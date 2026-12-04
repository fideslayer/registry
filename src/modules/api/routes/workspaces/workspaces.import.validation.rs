use semver::Version;

use super::super::super::export::WORKSPACE_TRANSFER_VERSION;
use crate::modules::api::service::ApiError;

/// Rejects import documents that do not use the current portable format.
pub(crate) fn validate_import_version(version: &Version) -> Result<(), ApiError> {
    if version != &WORKSPACE_TRANSFER_VERSION {
        return Err(ApiError::BadRequest(format!(
            "workspace import version must be {WORKSPACE_TRANSFER_VERSION}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use semver::Version;

    use super::validate_import_version;

    #[test]
    fn accepts_the_current_semantic_version_only() {
        assert!(validate_import_version(&Version::new(2, 0, 0)).is_ok());
        assert!(validate_import_version(&Version::new(2, 0, 1)).is_err());
    }
}
