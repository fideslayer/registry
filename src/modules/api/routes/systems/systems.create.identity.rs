use super::systems_route::{ApprovalScope, CreateSystemRequest, PlanApproval, PrGateApproval, System};
use crate::modules::api::{
    service::{systems_create_validation::required_system_name, ApiError},
    service::systems_create_validation::required_workspace_id,
};

/// Constructs a normalized System from a create request before authorization and persistence.
pub(crate) fn system_for_create_request(
    request: &CreateSystemRequest,
) -> Result<System, ApiError> {
    Ok(System {
        id: system_id(),
        name: required_system_name(&request.name)?,
        workspace_id: required_workspace_id(&request.workspace_id)?,
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: approval_scope(request.approval_scope.as_deref())?,
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
        plan_approval: PlanApproval::default(),
    })
}

/// Parses an optional approval scope request value. Omitted means `head_commit`.
pub(crate) fn approval_scope(value: Option<&str>) -> Result<ApprovalScope, ApiError> {
    value.map_or(Ok(ApprovalScope::default()), ApprovalScope::parse)
}

/// Generates an immutable opaque System identifier independent from mutable System attributes.
pub(crate) fn system_id() -> String {
    uuid::Uuid::new_v4().to_string()
}