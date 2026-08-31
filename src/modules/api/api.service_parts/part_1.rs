
use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{header, HeaderMap},
    response::Response,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

include!("../api.service.core_routes.rs");
include!("../typed_endpoints_openapi.rs");
#[path = "../routes/entity_versions/controller.rs"]
/// Provides explicit entity-version API actions.
mod entity_versions_controller;
#[path = "../routes/entity_versions/service.rs"]
/// Provides explicit immutable entity-version behavior.
mod entity_versions_service;
#[path = "../routes/flows/flow.entity.rs"]
/// Provides internal `flows_flow_entity` behavior.
mod flows_flow_entity;
#[path = "../routes/flows/flows.shared.rs"]
/// Provides internal `flows_route_service` behavior.
pub(crate) mod flows_route_service;
#[path = "../routes/flows/update.controller.rs"]
/// Provides internal `flows_update_controller` behavior.
mod flows_update_controller;
#[path = "../routes/flows/update.request.rs"]
/// Provides internal `flows_update_request` behavior.
mod flows_update_request;
#[path = "../routes/flows/update.service.rs"]
/// Provides internal `flows_update_service` behavior.
mod flows_update_service;
#[path = "../routes/health/health.controller.rs"]
/// Provides internal `health_route` behavior.
mod health_route;
#[path = "../routes/mcp/mcp.authorization.rs"]
/// Provides internal `mcp_authorization` behavior.
mod mcp_authorization;
#[path = "../routes/mcp/mcp.context.rs"]
/// Provides internal `mcp_context` behavior.
mod mcp_context;
#[path = "../routes/mcp/mcp.precondition.rs"]
/// Provides stateless MCP read-before-mutation flow capabilities.
mod mcp_precondition;
#[path = "../routes/mcp/flow_catalog_hash.rs"]
/// Provides Flow catalog hashing for stateless MCP capabilities.
mod mcp_precondition_hash;
#[path = "../routes/mcp/mcp.read_tools.rs"]
/// Provides internal `mcp_read_tools` behavior.
mod mcp_read_tools;
#[path = "../routes/mcp/mcp.read_authorization.rs"]
/// Provides System-membership checks for MCP resource reads.
mod mcp_read_authorization;
#[path = "../routes/mcp/mcp.read_evidence.rs"]
/// Provides MCP evidence-read projections.
mod mcp_read_evidence;
#[path = "../routes/mcp/mcp.read_flow_catalog.rs"]
/// Provides MCP Flow catalog reads.
mod mcp_read_flow_catalog;
#[path = "../routes/mcp/mcp.read_flow_detail.rs"]
/// Provides MCP Flow detail reads.
mod mcp_read_flow_detail;
#[path = "../routes/mcp/mcp.read_runs.rs"]
/// Provides MCP Run and report reads.
mod mcp_read_runs;
#[path = "../routes/mcp/mcp.controller.rs"]
/// Provides internal `mcp_route` behavior.
mod mcp_route;
#[path = "../routes/mcp/mcp.service.rs"]
/// Provides internal `mcp_service` behavior.
mod mcp_service;
#[path = "../routes/mcp/mcp.tool_catalog.rs"]
/// Defines MCP tool availability by authorization category.
mod mcp_tool_catalog;
#[path = "../routes/mcp/mcp.tools.rs"]
/// Provides internal `mcp_tools_impl` behavior.
mod mcp_tools_impl;
#[path = "../routes/mcp/mcp.types.rs"]
/// Provides internal `mcp_types` behavior.
mod mcp_types;
include!("../api.service.parallel_modules.rs");
#[path = "../routes/reports/reports.controller.rs"]
/// Provides internal `reports_route` behavior.
mod reports_route;
#[path = "../routes/reports/reports.contracts.rs"]
/// Provides typed contracts for report template operations.
mod reports_contracts;
#[path = "../routes/reports/reports.service.rs"]
/// Provides internal `reports_service` behavior.
mod reports_service;
#[path = "../routes/routes.service.rs"]
/// Provides internal `routes_service` behavior.
mod routes_service;
#[path = "../routes/routes.settings_environment.rs"]
/// Provides environment-backed API settings parsing.
mod routes_settings_environment;
#[path = "../routes/routes.state.rs"]
/// Provides internal `routes_state` behavior.
mod routes_state;
#[path = "../routes/routes.state.database.rs"]
/// Provides `PostgreSQL` connection lifecycle behavior for application state.
mod routes_state_database;
#[path = "../routes/runs/runs.adapter.rs"]
/// Provides internal `run_adapter_types` behavior.
mod run_adapter_types;
#[path = "../routes/runs/runs.create.service.rs"]
/// Provides internal `run_create_service` behavior.
mod run_create_service;
#[path = "../routes/runs/runs.service.rs"]
/// Provides internal `run_request_types` behavior.
mod run_request_types;
#[path = "../routes/runs/runs.state.rs"]
/// Provides internal `run_state_service` behavior.
mod run_state_service;
#[path = "../routes/runs/run_status.rs"]
/// Provides internal `run_status` behavior.
mod run_status;
#[path = "../routes/runs/runs.types.rs"]
/// Provides internal `run_types` behavior.
mod run_types;
