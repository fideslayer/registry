use super::systems_route::{CreateSystemRequest, System};
use crate::modules::api::service::ApiError;

/// Validates a non-empty opaque Workspace identifier.
pub(crate) fn required_workspace_id(value: &str) -> Result<String, ApiError> {
    let workspace_id = value.trim();
    if workspace_id.is_empty() {
        return Err(ApiError::BadRequest("workspace_id is required".to_string()));
    }
    Ok(workspace_id.to_string())
}

/// Validates and normalizes a System display name.
pub(crate) fn required_system_name(value: &str) -> Result<String, ApiError> {
    let name = value.trim();
    normalized_system_component(name)?;
    Ok(name.to_string())
}

/// Generates an immutable opaque System identifier. Display names and workspaces
/// are intentionally excluded so a rename can never change identity or collide
/// with a later system that reuses an earlier name.
pub(crate) fn system_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Performs the `normalized_system_component` internal operation.
fn normalized_system_component(value: &str) -> Result<String, ApiError> {
    let component = value.trim().to_ascii_lowercase().replace(' ', "-");
    if component.is_empty()
        || !component
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(ApiError::BadRequest(
            "name and workspace_id must contain only letters, digits, spaces, or hyphens"
                .to_string(),
        ));
    }
    Ok(component)
}

/// Constructs a normalized System from a create request before authorization and persistence.
pub(crate) fn system_for_create_request(request: &CreateSystemRequest) -> Result<System, ApiError> {
    let workspace_id = required_workspace_id(&request.workspace_id)?;
    let name = required_system_name(&request.name)?;
    Ok(System {
        id: system_id(),
        name,
        workspace_id,
    })
}
