use crate::modules::api::service::ApiError;

/// Rejects import documents that do not use the current portable format.
pub(crate) fn validate_import_version(version: u8) -> Result<(), ApiError> {
    if version != 2 {
        return Err(ApiError::BadRequest(
            "workspace import version must be 2".to_string(),
        ));
    }
    Ok(())
}
