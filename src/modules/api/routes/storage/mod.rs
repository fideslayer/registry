/// Provides internal `common` behavior.
mod common;
/// Provides immutable entity-version storage behavior.
mod entity_versions;
/// Provides relational environment-settings persistence behavior.
mod environment_settings;
/// Provides internal `flows_runs` behavior.
mod flows_runs;
/// Provides internal `reports` behavior.
mod reports;

/// Provides internal `run_suites` behavior.
mod run_suites;

/// Provides System test-plan persistence behavior.
mod run_plans;

use common::{
    json_insert, load_json, load_optional_json, ENTITY_VERSIONS, REPORTS, RUNS, RUN_SUITES,
};
pub(crate) use common::FLOWS;
pub(crate) use entity_versions::{load_entity_versions, save_entity_version};
pub(crate) use environment_settings::{load_environment_settings, save_environment_settings};
pub(crate) use flows_runs::{
    delete_flow, flow_has_runs, load_flow, load_flows, load_run, load_runs, save_flow, save_run,
};
pub(crate) use reports::{load_report, load_reports, save_report};

pub(crate) use run_suites::{load_run_suites, save_run_suite};
pub(crate) use run_plans::{load_run_plan, load_run_plans_for_commit, save_run_plan};
