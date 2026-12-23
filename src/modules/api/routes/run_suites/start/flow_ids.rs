/// Normalizes nonempty Flow identifiers for a grouped run request.
pub(super) fn normalize_ids(ids: Vec<String>, error: &str) -> Result<Vec<String>, super::ApiError> {
    let ids = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Err(super::ApiError::BadRequest(error.to_string()));
    }
    Ok(ids)
}
