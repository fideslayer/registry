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
include!("foundation_route_registrations.rs");
include!("../service_registrations/evidence_routes.rs");
include!("../service_registrations/report_and_flow.rs");
include!("../openapi_resources/typed_endpoints.rs");
#[path = "../routes/entity_versions/controller.rs"]
/// Provides explicit entity-version API actions.
mod entity_versions_controller;
#[path = "../routes/entity_versions/service.rs"]
/// Provides explicit immutable entity-version behavior.
mod entity_versions_service;
#[path = "../routes/flows/entity/entity.rs"]
/// Provides internal `flows_flow_entity` behavior.
mod flows_flow_entity;
#[path = "../routes/flows/flows.shared.rs"]
/// Provides internal `flows_route_service` behavior.
pub(crate) mod flows_route_service;
#[path = "../routes/flows/update_controller/controller.rs"]
/// Provides internal `flows_update_controller` behavior.
mod flows_update_controller;
#[path = "../routes/flows/update_request/request.rs"]
/// Provides internal `flows_update_request` behavior.
mod flows_update_request;
#[path = "../routes/flows/update_service/service.rs"]
/// Provides internal `flows_update_service` behavior.
pub(crate) mod flows_update_service;
#[path = "../routes/health/health.controller.rs"]
/// Provides internal `health_route` behavior.
mod health_route;
#[path = "../service_registrations/mcp.rs"]
/// Registers named MCP route responsibilities.
mod mcp_registrations;
pub(crate) use mcp_registrations::*;
include!("parallel_modules.rs");
#[path = "../routes/reports/controller/controller.rs"]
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
#[path = "../routes/web_app_links/web_app_url.rs"]
/// Provides the validated web app base for run page links.
mod routes_web_app_url;
#[path = "../routes/state/state.rs"]
/// Provides internal `routes_state` behavior.
mod routes_state;
#[path = "../routes/state/database.rs"]
/// Provides `PostgreSQL` connection lifecycle behavior for application state.
mod routes_state_database;
#[path = "../routes/state/mapped_operation.rs"]
/// Maps database operation errors for alternate API boundaries.
mod routes_state_mapped_operation;
#[path = "../routes/runs/run_status_service/runs.adapter.rs"]
/// Provides internal `run_adapter_types` behavior.
mod run_adapter_types;
#[path = "../routes/runs/run_create/runs.create.service.rs"]
/// Provides internal `run_create_service` behavior.
mod run_create_service;
#[path = "../routes/runs/run_entry/runs.service.rs"]
/// Provides internal `run_request_types` behavior.
mod run_request_types;
#[path = "../routes/runs/run_status_service/runs.state.rs"]
/// Provides internal `run_state_service` behavior.
mod run_state_service;
#[path = "../routes/runs/run_status_service/run_status.rs"]
/// Provides internal `run_status` behavior.
mod run_status;
#[path = "../routes/runs/run_query_contracts/runs.stored.types.rs"]
/// Isolates persisted Run records from public Run API contracts.
mod stored_types;
#[path = "../routes/runs/run_entry/runs.types.rs"]
/// Provides internal `run_types` behavior.
mod run_types;
#[path = "../routes/miss_reviews/classify/cause.rs"]
/// Defines miss causes and the improvements a miss report offers.
pub(crate) mod miss_cause;
#[path = "../routes/miss_reviews/store/types.rs"]
/// Defines the miss report and its request.
pub(crate) mod miss_types;
#[path = "../routes/miss_reviews/miss_reviews.service.rs"]
/// Serves miss reports: gaps found after an earlier Go.
pub(crate) mod miss_reviews_service;
