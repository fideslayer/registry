use std::collections::BTreeMap;

use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{
    can_view_system, empty_to_none, load_flows, normalized_system_id, now_iso,
    require_system_action, save_flow, truncate, ApiError, AppState,
};

#[cfg(test)]
#[path = "flows.service_tests.rs"]
mod flows_service_tests;

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Flow data used by the product API server.
pub struct Flow {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Owning System id. Product authorization is scoped to this shared System resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: String,
    /// Legacy fallback site URL for clients that have not moved to workspace environments.
    #[serde(alias = "target_url")]
    #[serde(default)]
    pub(crate) site_url: String,
    #[serde(default)]
    /// Legacy flow-owned environment prompts retained for backward compatibility.
    pub(crate) environments: BTreeMap<String, FlowEnvironment>,
    /// Goal value for this API data type.
    pub(crate) goal: String,
    /// Auth hint value for this API data type.
    pub(crate) auth_hint: Option<String>,
    /// Success hint value for this API data type.
    pub(crate) success_hint: Option<String>,
    #[serde(default)]
    /// Report template JSON that tells the agent which answers to return.
    pub(crate) report_template: Option<Value>,
    #[serde(default)]
    /// Requested number of child agents for the flow.
    pub(crate) agent_count: Option<u8>,
    #[serde(default)]
    /// Optional advanced child-agent roles.
    pub(crate) agent_roles: Option<Vec<String>>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
/// Named environment startup instruction for a flow.
pub struct FlowEnvironment {
    /// Product system this environment belongs to, for example a managed website.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_name: Option<String>,
    /// First-class target URL for this System Environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) site_url: Option<String>,
    /// Initial prompt prepended when running this environment.
    pub(crate) initial_prompt: String,
    /// Runtime field accepted for internal adapter selection; not exposed as a user choice.
    #[serde(default)]
    pub(crate) runtime: EnvironmentRuntime,
    /// Attribute-based access policy for this System boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) access_policy: Option<SystemAccessPolicy>,
}

#[path = "flows.access.rs"]
pub(crate) mod access_policy;
pub(crate) use access_policy::SystemAccessPolicy;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Runtime target enum retained for manager compatibility.
pub enum EnvironmentRuntime {
    #[default]
    /// Run as a Kubernetes Job/Pod through the runtime manager adapter.
    Kubernetes,
    /// Legacy local Docker-backed runtime manager path, not selectable by users.
    Docker,
    /// ECS/Fargate-backed production runtime manager path.
    Ecs,
}

#[derive(Debug, Deserialize)]
/// Create flow request data used by the product API server.
pub struct CreateFlowRequest {
    /// Owning System id for this Flow.
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Legacy fallback site URL for clients that have not moved to workspace environments.
    #[serde(default)]
    pub(crate) site_url: String,
    #[serde(default)]
    /// Legacy flow-owned environment prompts retained for backward compatibility.
    pub(crate) environments: BTreeMap<String, FlowEnvironment>,
    /// Goal value for this API data type.
    pub(crate) goal: String,
    /// Auth hint value for this API data type.
    pub(crate) auth_hint: Option<String>,
    /// Success hint value for this API data type.
    pub(crate) success_hint: Option<String>,
    /// Report template JSON that tells the agent which answers to return.
    pub(crate) report_template: Option<Value>,
    /// Requested number of child agents for the flow.
    pub(crate) agent_count: Option<u8>,
    /// Optional advanced child-agent roles.
    pub(crate) agent_roles: Option<Vec<String>>,
}

/// Lists only the flows that the request principal can view.
pub(crate) async fn list_visible_flows(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Vec<Flow>, ApiError> {
    let flows = {
        let mut db = state.lock_db()?;
        load_flows(&mut db)?
    };
    let mut visible = Vec::new();
    for flow in flows {
        let Some(system_id) = flow.system_id.as_deref() else {
            continue;
        };
        if can_view_system(state, headers, system_id).await? {
            visible.push(flow);
        }
    }
    Ok(visible)
}

/// Validates, authorizes, and persists a newly created flow.
pub(crate) async fn create_flow(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateFlowRequest,
) -> Result<Flow, ApiError> {
    let system_id = normalized_system_id(request.system_id.as_deref().unwrap_or_default())?;
    require_system_action(
        state,
        headers,
        &system_id,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    let flow = flow_for_create_request(request, system_id, Uuid::new_v4().to_string(), now_iso())?;

    let mut db = state.lock_db()?;
    save_flow(&mut db, &flow)?;
    Ok(flow)
}

fn flow_for_create_request(
    request: CreateFlowRequest,
    system_id: String,
    id: String,
    created_at: String,
) -> Result<Flow, ApiError> {
    if request.goal.trim().is_empty() {
        return Err(ApiError::BadRequest("goal is required".to_string()));
    }
    if !request
        .report_template
        .as_ref()
        .is_none_or(Value::is_object)
    {
        return Err(ApiError::BadRequest(
            "report_template must be a JSON object".to_string(),
        ));
    }

    Ok(Flow {
        id,
        system_id: Some(system_id),
        name: request
            .name
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| truncate(&request.goal, 40)),
        site_url: request.site_url,
        environments: request.environments,
        goal: request.goal,
        auth_hint: empty_to_none(request.auth_hint),
        success_hint: empty_to_none(request.success_hint),
        report_template: request.report_template,
        agent_count: request.agent_count,
        agent_roles: request.agent_roles,
        created_at,
    })
}
