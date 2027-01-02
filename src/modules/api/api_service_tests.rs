use super::service::*;
use serde_json::Value;
use std::path::PathBuf;
#[path = "test_database_wiring/database_support.rs"]
mod api_test_database_support;
use api_test_database_support::test_database_url;
pub(super) fn test_database() -> postgres::Client {
    api_test_database_support::test_database()
}
#[path = "test_harness/fixtures.rs"]
mod api_test_fixtures;
use api_test_fixtures::*;

#[path = "artifact_tests/tests.rs"]
mod artifacts_tests;
#[path = "test_harness/auth_support.rs"]
mod auth_test_support;
#[path = "environment_tests/tests.rs"]
mod environment_tests;
#[path = "evidence_tests/tests.rs"]
mod evidence_tests;
#[path = "api_gateway_signed_rest_auth_tests.rs"]
mod gateway_signed_rest_auth_tests;
#[path = "mcp_tests/tests.rs"]
mod mcp_tests;
#[path = "routes/workspaces/orphans/orphans.calls.rs"]
mod orphans_calls;
#[path = "routes/workspaces/orphans/failures/failures.auth_tests.rs"]
mod orphans_failures_auth_tests;
#[path = "routes/workspaces/orphans/failures/failures.ids_tests.rs"]
mod orphans_failures_ids_tests;
#[path = "routes/workspaces/orphans/failures/failures.partial_tests.rs"]
mod orphans_failures_partial_tests;
#[path = "routes/workspaces/orphans/failures/failures.request_tests.rs"]
mod orphans_failures_request_tests;
#[path = "routes/workspaces/orphans/orphans.support.rs"]
mod orphans_support;
#[path = "routes/workspaces/orphans/orphans.tests.rs"]
mod orphans_tests;
#[path = "parallel_tests/tests.rs"]
mod parallel_tests;
#[path = "pr_validations_support/auth_mock.rs"]
mod pr_validations_auth_mock;
#[path = "pr_validations_support/seed.rs"]
pub(crate) mod pr_validations_seed;
#[path = "routes/systems/systems_pr_fixtures/selection_tests.rs"]
mod pr_validations_selection_tests;
#[path = "routes/systems/systems_pr_fixtures/test_support.rs"]
pub(crate) mod pr_validations_test_support;
#[path = "routes/systems/systems_pr_fixtures/tests.rs"]
mod pr_validations_tests;
#[path = "routes/systems/systems.pr_validations_verdict_tests.rs"]
mod pr_validations_verdict_tests;
#[path = "routes/systems/github_repository/repository_systems/test_support.rs"]
mod repository_systems_test_support;
#[path = "routes/systems/github_repository/repository_systems/tests.rs"]
mod repository_systems_tests;
#[path = "routes/runs/run_github_context_tests/runs.check_progress_plan_tests.rs"]
mod run_check_progress_plan_tests;
#[path = "routes/runs/run_github_context_tests/runs.check_progress_tests.rs"]
mod run_check_progress_tests;
#[path = "routes/runs/run_github_context_tests/runs.github_context_persistence_tests.rs"]
mod run_github_context_persistence_tests;
#[path = "routes/runs/run_github_context_tests/runs.github_context_tests.rs"]
mod run_github_context_tests;
#[path = "run_suites_api/domain.rs"]
mod run_suites_domain_tests;
#[path = "api_run_suites_tests.rs"]
mod run_suites_tests;
#[path = "runs_list_service/tests.rs"]
mod runs_list_service_tests;
#[path = "runs_tests/tests.rs"]
mod runs_tests;
#[path = "runs_visibility/tests.rs"]
mod runs_visibility_tests;
#[path = "scoped_registry_token/scoped_token_list_tests.rs"]
mod scoped_token_list_tests;
#[path = "settings_tests/tests.rs"]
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
#[path = "systems_api_tests/members.rs"]
mod system_members_tests;
#[path = "systems_api_tests/service.rs"]
mod systems_service_tests;
#[path = "systems_api_tests/tests.rs"]
mod systems_tests;
#[path = "token_attribute_profile/tests.rs"]
mod token_attribute_profile_tests;
#[path = "user_management_tests/tests.rs"]
mod user_management_tests;
#[path = "openapi_suites/versioning.rs"]
mod versioning_tests;
#[path = "system_access/viewable_systems_tests.rs"]
mod viewable_systems_tests;
#[path = "workspace_detail/tests.rs"]
mod workspace_detail_tests;
#[path = "workspace_export/tests.rs"]
mod workspace_export_tests;
#[path = "workspace_tests/workspace_import_tests.rs"]
mod workspace_import_tests;
#[path = "workspace_proxy/test_support.rs"]
mod workspace_proxy_test_support;
#[path = "workspace_writes/tests.rs"]
mod workspace_writes_tests;
#[path = "workspace_tests/workspaces_tests.rs"]
mod workspaces_tests;
