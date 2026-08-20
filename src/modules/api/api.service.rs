#![allow(clippy::pub_use, reason = "service module exports API entry types")]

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

#[path = "api.error.rs"]
/// Provides internal `api_error` behavior.
mod api_error;
#[path = "routes/artifacts/artifacts.controller.rs"]
/// Provides internal `artifacts_route` behavior.
mod artifacts_route;
#[path = "routes/client_auth_diagnostics/controller.rs"]
/// Provides internal `client_auth_diagnostics` behavior.
mod client_auth_diagnostics;
#[path = "api.comparison.rs"]
/// Provides internal `comparison` behavior.
mod comparison;
#[path = "api.comparison.helpers.rs"]
/// Provides internal `comparison_helpers` behavior.
mod comparison_helpers;
#[path = "routes/evidence/comparison.types.rs"]
/// Provides internal `comparison_types` behavior.
mod comparison_types;
#[path = "api.database_thread.rs"]
/// Provides internal `database_thread` behavior.
mod database_thread;
#[path = "routes/environments/environment.key.rs"]
/// Provides internal `environment_key` behavior.
mod environment_key;
#[path = "routes/environments/environment.ref.rs"]
/// Provides internal `environment_ref` behavior.
mod environment_ref;
#[path = "routes/evidence/evidence.adapter_status.rs"]
/// Provides internal `evidence_adapter_status` behavior.
mod evidence_adapter_status;
#[path = "routes/evidence/evidence.artifacts.rs"]
/// Provides internal `evidence_artifacts` behavior.
mod evidence_artifacts;
#[path = "routes/evidence/evidence.langsmith.rs"]
/// Provides internal `evidence_langsmith` behavior.
mod evidence_langsmith;
#[path = "routes/evidence/evidence.progress.rs"]
/// Provides internal `evidence_progress` behavior.
mod evidence_progress;
#[path = "routes/evidence/evidence.report.rs"]
/// Provides internal `evidence_report` behavior.
mod evidence_report;
#[path = "routes/evidence/evidence.report_text.rs"]
/// Provides internal `evidence_report_text` behavior.
mod evidence_report_text;
#[path = "routes/evidence/evidence.controller.rs"]
/// Provides internal `evidence_route` behavior.
mod evidence_route;
#[path = "routes/evidence/evidence.service.rs"]
/// Provides internal `evidence_service` behavior.
mod evidence_service;
#[path = "routes/evidence/evidence.trace.rs"]
/// Provides internal `evidence_trace` behavior.
mod evidence_trace;
#[path = "routes/evidence/evidence.types.rs"]
/// Provides internal `evidence_types` behavior.
mod evidence_types;
#[path = "routes/flows/create/controller.rs"]
/// Provides internal `flows_create_controller` behavior.
mod flows_create_controller;
#[path = "routes/flows/create.request.rs"]
/// Provides internal `flows_create_request` behavior.
mod flows_create_request;
#[path = "routes/flows/create/service.rs"]
/// Provides internal `flows_create_service` behavior.
mod flows_create_service;
#[path = "routes/flows/get/controller.rs"]
/// Provides internal `flows_get_controller` behavior.
mod flows_get_controller;
#[path = "routes/flows/get/service.rs"]
/// Provides internal `flows_get_service` behavior.
mod flows_get_service;
#[path = "routes/flows/list/controller.rs"]
/// Provides internal `flows_list_controller` behavior.
mod flows_list_controller;
#[path = "routes/flows/list/service.rs"]
/// Provides internal `flows_list_service` behavior.
mod flows_list_service;
#[path = "routes/flows/flows.shared.rs"]
/// Provides internal `flows_route_service` behavior.
pub(crate) mod flows_route_service;
#[path = "routes/flows/update.controller.rs"]
/// Provides internal `flows_update_controller` behavior.
mod flows_update_controller;
#[path = "routes/flows/update.request.rs"]
/// Provides internal `flows_update_request` behavior.
mod flows_update_request;
#[path = "routes/flows/update.service.rs"]
/// Provides internal `flows_update_service` behavior.
mod flows_update_service;
#[path = "routes/health/health.controller.rs"]
/// Provides internal `health_route` behavior.
mod health_route;
#[path = "routes/mcp/mcp.authorization.rs"]
/// Provides internal `mcp_authorization` behavior.
mod mcp_authorization;
#[path = "routes/mcp/mcp.context.rs"]
/// Provides internal `mcp_context` behavior.
mod mcp_context;
#[path = "routes/mcp/mcp.read_tools.rs"]
/// Provides internal `mcp_read_tools` behavior.
mod mcp_read_tools;
#[path = "routes/mcp/mcp.controller.rs"]
/// Provides internal `mcp_route` behavior.
mod mcp_route;
#[path = "routes/mcp/mcp.service.rs"]
/// Provides internal `mcp_service` behavior.
mod mcp_service;
#[path = "routes/mcp/mcp.tools.rs"]
/// Provides internal `mcp_tools_impl` behavior.
mod mcp_tools_impl;
#[path = "routes/mcp/mcp.types.rs"]
/// Provides internal `mcp_types` behavior.
mod mcp_types;
#[path = "api.parallel.rs"]
/// Parallel-agent review helpers for the product API service.
mod parallel;
#[path = "api.parallel.policy.rs"]
/// Provides internal `parallel_policy` behavior.
mod parallel_policy;
#[path = "routes/parallel/parallel.types.rs"]
/// Provides internal `parallel_types` behavior.
mod parallel_types;
#[path = "routes/reports/reports.controller.rs"]
/// Provides internal `reports_route` behavior.
mod reports_route;
#[path = "routes/reports/reports.service.rs"]
/// Provides internal `reports_service` behavior.
mod reports_service;
#[path = "routes/routes.service.rs"]
/// Provides internal `routes_service` behavior.
mod routes_service;
#[path = "routes/routes.state.rs"]
/// Provides internal `routes_state` behavior.
mod routes_state;
#[path = "routes/runs/runs.adapter.rs"]
/// Provides internal `run_adapter_types` behavior.
mod run_adapter_types;
#[path = "routes/runs/runs.create.service.rs"]
/// Provides internal `run_create_service` behavior.
mod run_create_service;
#[path = "routes/runs/runs.service.rs"]
/// Provides internal `run_request_types` behavior.
mod run_request_types;
#[path = "routes/runs/runs.state.rs"]
/// Provides internal `run_state_service` behavior.
mod run_state_service;
#[path = "routes/runs/run_status.rs"]
/// Provides internal `run_status` behavior.
mod run_status;
#[path = "routes/runs/runs.types.rs"]
/// Provides internal `run_types` behavior.
mod run_types;
#[path = "routes/runs/runs.crud.controller.rs"]
/// Provides internal `runs_crud_controller` behavior.
mod runs_crud_controller;
#[path = "routes/runs/runs.crud.service.rs"]
/// Provides internal `runs_crud_service` behavior.
mod runs_crud_service;
#[path = "routes/runs/runs.lifecycle.controller.rs"]
/// Provides internal `runs_lifecycle` behavior.
mod runs_lifecycle;
#[path = "routes/runs/runs.lifecycle.service.rs"]
/// Provides internal `runs_lifecycle_service` behavior.
mod runs_lifecycle_service;
#[path = "routes/runs/runs.list.service.rs"]
/// Provides internal `runs_list_service` behavior.
pub(crate) mod runs_list_service;
#[path = "routes/runs/runs.controller.rs"]
/// Provides internal `runs_route` behavior.
mod runs_route;
#[path = "routes/runs/runs.startup.service.rs"]
/// Provides internal `runs_startup` behavior.
mod runs_startup;
#[path = "routes/runs/runs.status.service.rs"]
/// Provides internal `runs_status` behavior.
mod runs_status;

#[path = "routes/settings/settings.controller.rs"]
/// Provides internal `settings_route` behavior.
mod settings_route;
#[path = "routes/settings/settings.service.rs"]
/// Provides internal `settings_service` behavior.
mod settings_service;
#[path = "routes/settings/settings.types.rs"]
/// Provides internal `settings_types` behavior.
mod settings_types;
#[path = "routes/storage/mod.rs"]
/// Provides internal `storage_service` behavior.
mod storage_service;
#[path = "system_access.rs"]
/// Provides internal `system_access` behavior.
mod system_access;
#[path = "routes/system_members/mod.rs"]
/// Provides internal `system_members` behavior.
mod system_members;
#[path = "routes/systems/systems.authorization.rs"]
/// Provides internal `systems_authorization` behavior.
pub(crate) mod systems_authorization;
#[path = "routes/systems/systems.create.rs"]
/// Provides internal `systems_create` behavior.
pub(crate) mod systems_create;
#[path = "routes/systems/systems.repository.rs"]
/// Provides internal `systems_repository` behavior.
pub(crate) mod systems_repository;
#[path = "routes/systems/systems.controller.rs"]
/// Provides internal `systems_route` behavior.
mod systems_route;
#[path = "routes/systems/systems.service.rs"]
/// Provides internal `systems_service` behavior.
pub(crate) mod systems_service;
#[path = "routes/token_attribute_profile/controller.rs"]
/// Provides internal `token_attribute_profile` behavior.
mod token_attribute_profile;
#[path = "routes/evidence/trace.types.rs"]
/// Provides internal `trace_types` behavior.
mod trace_types;
#[path = "user_management.rs"]
/// Provides internal `user_management` behavior.
mod user_management;
#[path = "user_management.settings.rs"]
/// Provides internal `user_management_settings` behavior.
mod user_management_settings;
#[path = "routes/validations/create/controller.rs"]
/// Provides internal `validations_create_controller` behavior.
mod validations_create_controller;
#[path = "routes/validations/create/service.rs"]
/// Provides internal `validations_create_service` behavior.
mod validations_create_service;
#[path = "routes/validations/list/controller.rs"]
/// Provides internal `validations_list_controller` behavior.
mod validations_list_controller;
#[path = "routes/validations/list/service.rs"]
/// Provides internal `validations_list_service` behavior.
mod validations_list_service;
#[path = "routes/validations/validations.requirements.rs"]
/// Provides internal `validations_requirements` behavior.
mod validations_requirements;
#[path = "routes/validations/validations.shared.rs"]
/// Provides internal `validations_shared` behavior.
pub(crate) mod validations_shared;
#[path = "routes/validations/validations.start.rs"]
/// Provides internal `validations_start` behavior.
mod validations_start;
#[path = "routes/validations/validations.synthesis.rs"]
/// Provides internal `validations_synthesis` behavior.
mod validations_synthesis;
#[path = "routes/validations/validations.types.rs"]
/// Provides internal `validations_types` behavior.
mod validations_types;
#[path = "routes/workspaces/workspaces.proxy.rs"]
/// Provides internal `workspaces_proxy` behavior.
pub(crate) mod workspaces_proxy;
#[path = "routes/workspaces/workspaces.controller.rs"]
/// Provides internal `workspaces_route` behavior.
mod workspaces_route;
#[path = "routes/workspaces/workspaces.writes.rs"]
/// Provides internal `workspaces_writes` behavior.
mod workspaces_writes;

include!("typed_endpoints_openapi.rs");
