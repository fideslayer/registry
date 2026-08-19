use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, Query};

use super::flows_route_service::access_policy::SystemAction;
use super::mcp_context::GatewayPrincipal;
use super::{authorize_system_member, mcp_error, Flow, McpError};
use crate::modules::api::query::query_optional;

/// Returns flows visible to a verified gateway principal.
pub(crate) fn visible_flows(
    db: &mut Client,
    flows: Vec<Flow>,
    principal: &GatewayPrincipal,
) -> Vec<Flow> {
    flows
        .into_iter()
        .filter(|flow| {
            can_access_flow(db, flow, principal, SystemAction::ViewSystem).unwrap_or(false)
        })
        .collect()
}

/// Requires persisted System membership for a flow action.
pub(crate) fn require_flow_access(
    db: &mut Client,
    flow: &Flow,
    principal: &GatewayPrincipal,
    action: SystemAction,
) -> Result<(), McpError> {
    if can_access_flow(db, flow, principal, action)? {
        Ok(())
    } else {
        Err(forbidden())
    }
}

/// Checks a flow's System mapping, workspace boundary, and stored member role.
fn can_access_flow(
    db: &mut Client,
    flow: &Flow,
    principal: &GatewayPrincipal,
    action: SystemAction,
) -> Result<bool, McpError> {
    let Some(system_id) = flow.system_id.as_deref() else {
        return Ok(false);
    };
    if system_workspace_id(db, system_id)?.as_deref() != Some(principal.workspace_id.as_str()) {
        return Ok(false);
    }
    authorize_system_member(db, system_id, &principal.user_id, action).map_err(api_error)
}

/// Finds the workspace for the stable persisted System identity.
fn system_workspace_id(db: &mut Client, system_id: &str) -> Result<Option<String>, McpError> {
    let system_id = uuid::Uuid::parse_str(system_id).map_err(|_error| forbidden())?;
    query_optional(
        db,
        Query::select()
            .column(Alias::new("workspace_id"))
            .from(Alias::new("systems"))
            .and_where(Expr::col(Alias::new("id")).eq(system_id))
            .to_owned(),
        |row| row.try_get(0),
    )
    .map_err(|_error| forbidden())
}

/// Converts storage failures into a generic MCP authorization error.
fn api_error(_: super::ApiError) -> McpError {
    forbidden()
}

/// Returns a generic failure that does not reveal resource existence.
fn forbidden() -> McpError {
    mcp_error(-32000, "MCP authorization failed")
}
