use super::service::*;
use serde_json::Value;
use std::path::PathBuf;
#[path = "api_test_database_support.rs"]
mod api_test_database_support;
use api_test_database_support::test_database_url;
pub(super) fn test_database() -> postgres::Client {
    api_test_database_support::test_database()
}
#[path = "api_test_fixtures.rs"]
mod api_test_fixtures;
use api_test_fixtures::*;

#[path = "api_artifacts_tests.rs"]
mod artifacts_tests;
#[path = "api_auth_test_support_tests.rs"]
mod auth_test_support;
#[path = "api_environment_tests.rs"]
mod environment_tests;
#[path = "api_evidence_tests.rs"]
mod evidence_tests;
#[path = "api_gateway_signed_rest_auth_tests.rs"]
mod gateway_signed_rest_auth_tests;
#[path = "api_mcp_tests.rs"]
mod mcp_tests;
#[path = "api_parallel_tests.rs"]
mod parallel_tests;
#[path = "pr_validations_support/auth_mock.rs"]
mod pr_validations_auth_mock;
#[path = "pr_validations_support/seed.rs"]
mod pr_validations_seed;
#[path = "routes/systems/systems_pr_fixtures/selection_tests.rs"]
mod pr_validations_selection_tests;
#[path = "routes/systems/systems_pr_fixtures/test_support.rs"]
pub(crate) mod pr_validations_test_support;
#[path = "routes/systems/systems_pr_fixtures/tests.rs"]
mod pr_validations_tests;
#[path = "routes/systems/systems.pr_validations_verdict_tests.rs"]
mod pr_validations_verdict_tests;
#[path = "routes/systems/github_repository/repository_systems_test_support.rs"]
mod repository_systems_test_support;
#[path = "routes/systems/github_repository/repository_systems_tests.rs"]
mod repository_systems_tests;
#[path = "routes/runs/runs.github_context_persistence_tests.rs"]
mod run_github_context_persistence_tests;
#[path = "routes/runs/runs.github_context_tests.rs"]
mod run_github_context_tests;
#[path = "api_run_suites_domain_tests.rs"]
mod run_suites_domain_tests;
#[path = "api_run_suites_tests.rs"]
mod run_suites_tests;
#[path = "api_runs_list_service_tests.rs"]
mod runs_list_service_tests;
#[path = "api_runs_tests.rs"]
mod runs_tests;
#[path = "api_runs_visibility_tests.rs"]
mod runs_visibility_tests;
#[path = "scoped_registry_token/scoped_token_list_tests.rs"]
mod scoped_token_list_tests;
#[path = "api_settings_tests.rs"]
mod settings_tests;
#[path = "system_delete/access_tests.rs"]
mod system_delete_access_tests;
#[path = "system_delete/assertions.rs"]
mod system_delete_assertions;
#[path = "system_delete/test_support.rs"]
mod system_delete_test_support;
#[path = "system_delete/tests.rs"]
mod system_delete_tests;
#[path = "routes/systems/github_repository/test_support.rs"]
mod system_github_repository_test_support;
#[path = "routes/systems/github_repository/tests.rs"]
mod system_github_repository_tests;
#[path = "api_system_members_tests.rs"]
mod system_members_tests;
#[path = "api_systems_service_tests.rs"]
mod systems_service_tests;
#[path = "api_systems_tests.rs"]
mod systems_tests;
#[path = "api_token_attribute_profile_tests.rs"]
mod token_attribute_profile_tests;
#[path = "user_management_tests/tests.rs"]
mod user_management_tests;
#[path = "api_versioning_tests.rs"]
mod versioning_tests;
#[path = "api_workspace_detail_tests.rs"]
mod workspace_detail_tests;
#[path = "workspace_export/tests.rs"]
mod workspace_export_tests;
#[path = "api_workspace_import_tests.rs"]
mod workspace_import_tests;
#[path = "workspace_proxy/test_support.rs"]
mod workspace_proxy_test_support;
#[path = "workspace_writes/tests.rs"]
mod workspace_writes_tests;
#[path = "api_workspaces_tests.rs"]
mod workspaces_tests;
