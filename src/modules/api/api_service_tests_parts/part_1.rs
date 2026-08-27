use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::Value;

use postgres::{Client, NoTls};

use super::service::*;

#[path = "../api_artifacts_tests.rs"]
mod artifacts_tests;
#[path = "../api_auth_test_support_tests.rs"]
mod auth_test_support;
#[path = "../api_environment_tests.rs"]
mod environment_tests;
#[path = "../api_evidence_tests.rs"]
mod evidence_tests;

#[path = "../api_mcp_tests.rs"]
mod mcp_tests;
#[path = "../api_parallel_tests.rs"]
mod parallel_tests;
#[path = "../api_runs_list_service_tests.rs"]
mod runs_list_service_tests;
#[path = "../api_runs_tests.rs"]
mod runs_tests;
#[path = "../api_settings_tests.rs"]
mod settings_tests;
#[path = "../api_system_members_tests.rs"]
mod system_members_tests;
#[path = "../api_systems_service_tests.rs"]
mod systems_service_tests;
#[path = "../api_systems_tests.rs"]
mod systems_tests;
#[path = "../api_token_attribute_profile_tests.rs"]
mod token_attribute_profile_tests;
#[path = "../api_user_management_tests.rs"]
mod user_management_tests;
#[path = "../api_validations_domain_tests.rs"]
mod validations_domain_tests;
#[path = "../api_validations_tests.rs"]
mod validations_tests;
#[path = "../api_versioning_tests.rs"]
mod versioning_tests;
#[path = "../api_workspace_detail_tests.rs"]
mod workspace_detail_tests;
#[path = "../api_workspace_export_tests.rs"]
mod workspace_export_tests;
#[path = "../api_workspace_import_tests.rs"]
mod workspace_import_tests;
#[path = "../api_workspace_proxy_test_support.rs"]
mod workspace_proxy_test_support;
#[path = "../api_workspace_writes_tests.rs"]
mod workspace_writes_tests;
#[path = "../api_workspaces_tests.rs"]
mod workspaces_tests;

static TEST_DATABASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(super) fn test_database() -> Client {
    Client::connect(&test_database_url(), NoTls).expect("PostgreSQL test database")
}

pub(super) fn test_database_url() -> String {
    let base = std::env::var("TEST_DATABASE_URL").expect(
        "TEST_DATABASE_URL must point at PostgreSQL; tests create isolated databases on that server",
    );
    std::thread::spawn(move || {
        let (prefix, _) = base
            .rsplit_once('/')
            .expect("TEST_DATABASE_URL includes a database name");
        let database_name = format!(
            "registry_test_{}_{}",
            std::process::id(),
            TEST_DATABASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        );
        let mut admin =
            Client::connect(&format!("{prefix}/postgres"), NoTls).expect("PostgreSQL test server");
        admin
            .batch_execute(&format!("CREATE DATABASE {database_name}"))
            .expect("create isolated PostgreSQL test database");
        format!("{prefix}/{database_name}")
    })
    .join()
    .expect("test database worker did not panic")
}
