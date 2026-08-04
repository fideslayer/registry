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
#[path = "routes/flows/flows.controller.rs"]
mod flows_route;
#[path = "routes/flows/flows.service.rs"]
pub(crate) mod flows_route_service;
#[path = "routes/health/health.controller.rs"]
mod health_route;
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
#[path = "routes/release_checks/release_checks.requirements.rs"]
mod release_checks_requirements;
#[path = "routes/release_checks/release_checks.controller.rs"]
mod release_checks_route;
#[path = "routes/release_checks/release_checks.start.rs"]
mod release_checks_start;
#[path = "routes/release_checks/release_checks.synthesis.rs"]
mod release_checks_synthesis;
#[path = "routes/release_checks/release_checks.types.rs"]
mod release_checks_types;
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
#[path = "routes/runs/runs.lifecycle.controller.rs"]
mod runs_lifecycle;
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
#[path = "routes/schedules/schedules.time.rs"]
mod schedules_time;
#[path = "routes/schedules/schedules.types.rs"]
mod schedules_types;
#[path = "routes/settings/settings.controller.rs"]
mod settings_route;
#[path = "routes/settings/settings.types.rs"]
mod settings_types;
#[path = "routes/routes.storage.rs"]
mod storage_service;
#[path = "system_access.rs"]
mod system_access;
#[path = "routes/system_members/mod.rs"]
mod system_members;
#[path = "routes/evidence/trace.types.rs"]
mod trace_types;
#[path = "user_management.rs"]
mod user_management;
#[path = "user_management.settings.rs"]
mod user_management_settings;

include!("api.exports.rs");
