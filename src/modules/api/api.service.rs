#![allow(clippy::pub_use, reason = "service module exports API entry types")]
#![allow(
    clippy::missing_docs_in_private_items,
    reason = "module wiring is self-describing"
)]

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
mod api_error;
#[path = "routes/artifacts/artifacts.controller.rs"]
mod artifacts_route;
#[path = "api.comparison.rs"]
mod comparison;
#[path = "api.comparison.helpers.rs"]
mod comparison_helpers;
#[path = "routes/evidence/comparison.types.rs"]
mod comparison_types;
#[path = "api.database_thread.rs"]
mod database_thread;
#[path = "routes/environments/environment.key.rs"]
mod environment_key;
#[path = "routes/environments/environment.ref.rs"]
mod environment_ref;
#[path = "routes/evidence/evidence.adapter_status.rs"]
mod evidence_adapter_status;
#[path = "routes/evidence/evidence.artifacts.rs"]
mod evidence_artifacts;
#[path = "routes/evidence/evidence.langsmith.rs"]
mod evidence_langsmith;
#[path = "routes/evidence/evidence.progress.rs"]
mod evidence_progress;
#[path = "routes/evidence/evidence.report.rs"]
mod evidence_report;
#[path = "routes/evidence/evidence.report_text.rs"]
mod evidence_report_text;
#[path = "routes/evidence/evidence.controller.rs"]
mod evidence_route;
#[path = "routes/evidence/evidence.service.rs"]
mod evidence_service;
#[path = "routes/evidence/evidence.trace.rs"]
mod evidence_trace;
#[path = "routes/evidence/evidence.types.rs"]
mod evidence_types;
#[path = "routes/flows/create/controller.rs"]
mod flows_create_controller;
#[path = "routes/flows/create/service.rs"]
mod flows_create_service;
#[path = "routes/flows/list/controller.rs"]
mod flows_list_controller;
#[path = "routes/flows/list/service.rs"]
mod flows_list_service;
#[path = "routes/flows/flows.shared.rs"]
pub(crate) mod flows_route_service;
#[path = "routes/flows/update.controller.rs"]
mod flows_update_controller;
#[path = "routes/flows/update.service.rs"]
mod flows_update_service;
#[path = "routes/health/health.controller.rs"]
mod health_route;
#[path = "routes/mcp/mcp.authorization.rs"]
mod mcp_authorization;
#[path = "routes/mcp/mcp.context.rs"]
mod mcp_context;
#[path = "routes/mcp/mcp.read_tools.rs"]
mod mcp_read_tools;
#[path = "routes/mcp/mcp.controller.rs"]
mod mcp_route;
#[path = "routes/mcp/mcp.service.rs"]
mod mcp_service;
#[path = "routes/mcp/mcp.tools.rs"]
mod mcp_tools_impl;
#[path = "routes/mcp/mcp.types.rs"]
mod mcp_types;
#[path = "api.parallel.rs"]
/// Parallel-agent review helpers for the product API service.
mod parallel;
#[path = "api.parallel.policy.rs"]
mod parallel_policy;
#[path = "routes/parallel/parallel.types.rs"]
mod parallel_types;
#[path = "routes/reports/reports.controller.rs"]
mod reports_route;
#[path = "routes/reports/reports.service.rs"]
mod reports_service;
#[path = "routes/routes.service.rs"]
mod routes_service;
#[path = "routes/routes.state.rs"]
mod routes_state;
#[path = "routes/runs/runs.adapter.rs"]
mod run_adapter_types;
#[path = "routes/runs/runs.create.service.rs"]
mod run_create_service;
#[path = "routes/runs/runs.service.rs"]
mod run_request_types;
#[path = "routes/runs/runs.state.rs"]
mod run_state_service;
#[path = "routes/runs/runs.types.rs"]
mod run_types;
#[path = "routes/runs/runs.crud.controller.rs"]
mod runs_crud_controller;
#[path = "routes/runs/runs.crud.service.rs"]
mod runs_crud_service;
#[path = "routes/runs/runs.lifecycle.controller.rs"]
mod runs_lifecycle;
#[path = "routes/runs/runs.lifecycle.service.rs"]
mod runs_lifecycle_service;
#[path = "routes/runs/runs.list.service.rs"]
pub(crate) mod runs_list_service;
#[path = "routes/runs/runs.controller.rs"]
mod runs_route;
#[path = "routes/runs/runs.startup.service.rs"]
mod runs_startup;
#[path = "routes/runs/runs.status.service.rs"]
mod runs_status;
#[path = "routes/schedules/schedules.process.rs"]
mod schedules_process;
#[path = "routes/schedules/schedules.controller.rs"]
mod schedules_route;
#[path = "routes/schedules/schedules.service.rs"]
mod schedules_service;
#[path = "routes/schedules/schedules.time.rs"]
mod schedules_time;
#[path = "routes/schedules/schedules.types.rs"]
mod schedules_types;
#[path = "routes/settings/settings.controller.rs"]
mod settings_route;
#[path = "routes/settings/settings.service.rs"]
mod settings_service;
#[path = "routes/settings/settings.types.rs"]
mod settings_types;
#[path = "routes/storage/mod.rs"]
mod storage_service;
#[path = "system_access.rs"]
mod system_access;
#[path = "routes/system_members/mod.rs"]
mod system_members;
#[path = "routes/systems/systems.authorization.rs"]
pub(crate) mod systems_authorization;
#[path = "routes/systems/systems.create.rs"]
pub(crate) mod systems_create;
#[path = "routes/systems/systems.repository.rs"]
pub(crate) mod systems_repository;
#[path = "routes/systems/systems.controller.rs"]
mod systems_route;
#[path = "routes/systems/systems.service.rs"]
pub(crate) mod systems_service;
#[path = "routes/token_attribute_profile/controller.rs"]
mod token_attribute_profile;
#[path = "routes/evidence/trace.types.rs"]
mod trace_types;
#[path = "user_management.rs"]
mod user_management;
#[path = "user_management.settings.rs"]
mod user_management_settings;
#[path = "routes/validations/create/controller.rs"]
mod validations_create_controller;
#[path = "routes/validations/create/service.rs"]
mod validations_create_service;
#[path = "routes/validations/list/controller.rs"]
mod validations_list_controller;
#[path = "routes/validations/list/service.rs"]
mod validations_list_service;
#[path = "routes/validations/validations.requirements.rs"]
mod validations_requirements;
#[path = "routes/validations/validations.shared.rs"]
pub(crate) mod validations_shared;
#[path = "routes/validations/validations.start.rs"]
mod validations_start;
#[path = "routes/validations/validations.synthesis.rs"]
mod validations_synthesis;
#[path = "routes/validations/validations.types.rs"]
mod validations_types;
#[path = "routes/workspaces/workspaces.proxy.rs"]
pub(crate) mod workspaces_proxy;
#[path = "routes/workspaces/workspaces.controller.rs"]
mod workspaces_route;
#[path = "routes/workspaces/workspaces.writes.rs"]
mod workspaces_writes;

/// Aggregate Utoipa document for every typed product endpoint.
#[derive(utoipa::OpenApi)]
#[openapi(paths(
    artifacts_route::artifact,
    crate::modules::api::routes::openapi::openapi_json,
    crate::modules::api::routes::openapi::swagger_ui,
    crate::modules::api::routes::openapi::swagger_ui_trailing_slash_openapi,
    flows_create_controller::create_flow,
    flows_list_controller::list_flows,
    flows_update_controller::get_flow,
    flows_update_controller::update_flow,
    health_route::health,
    mcp_route::mcp,
    reports_route::list_reports,
    reports_route::create_report,
    reports_route::get_report,
    reports_route::update_report,
    reports_route::delete_report,
    runs_route::list_runs,
    runs_crud_controller::create_run,
    runs_crud_controller::get_run,
    runs_crud_controller::update_run,
    runs_crud_controller::delete_run,
    evidence_route::get_evidence,
    runs_lifecycle::start_run,
    runs_lifecycle::execute_run,
    runs_lifecycle::stop_run,
    runs_lifecycle::review_run,
    runs_lifecycle::archive_run,
    runs_lifecycle::unarchive_run,
    system_members::controller::list_system_members,
    system_members::controller::upsert_system_member,
    system_members::controller::remove_system_member,
    systems_route::list_systems,
    systems_route::get_system,
    systems_route::create_system,
    systems_route::update_system,
    systems_route::delete_system,
    schedules_route::list_schedules,
    schedules_route::list_system_schedules,
    schedules_route::create_schedule,
    schedules_route::create_system_schedule,
    schedules_route::pause_schedule,
    schedules_route::resume_schedule,
    settings_route::get_environment_settings,
    settings_route::update_environment_settings,
    token_attribute_profile::get_token_attribute_profile,
    token_attribute_profile::put_token_attribute_profile,
    validations_list_controller::list_release_checks_alias,
    validations_create_controller::create_validation,
    validations_create_controller::create_release_check_alias,
    validations_list_controller::list_validations,
    validations_start::start_runs_alias,
    validations_start::start_validation_runs,
    workspaces_route::list_workspaces,
    workspaces_writes::create_workspace,
    workspaces_route::get_workspace,
    workspaces_writes::update_workspace,
    workspaces_writes::archive_workspace,
    workspaces_route::list_workspace_memberships,
    workspaces_route::create_workspace_membership,
    workspaces_route::update_workspace_membership,
    workspaces_route::delete_workspace_membership,
    workspaces_route::export_workspace,
    workspaces_route::import_workspace
))]
pub(crate) struct TypedEndpointsOpenApi;

include!("api.exports.rs");
