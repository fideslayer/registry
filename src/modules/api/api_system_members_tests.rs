use super::*;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use std::path::PathBuf;

const MARKETING_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";
const BILLING_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000002";

#[test]
fn system_members_persist_roles_per_system() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    seed_system(&mut db, MARKETING_SYSTEM_ID, "Marketing");

    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: MARKETING_SYSTEM_ID.to_string(),
            user_id: "ofek".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: MARKETING_SYSTEM_ID.to_string(),
            user_id: "qa".to_string(),
            role: SystemMemberRole::Manager,
        },
    )
    .expect("save manager");

    let members = load_system_members_for_test(&mut db, MARKETING_SYSTEM_ID).expect("load members");

    assert_eq!(members.len(), 2);
    assert_eq!(members[0].user_id, "ofek");
    assert_eq!(members[0].role, SystemMemberRole::Owner);
    assert_eq!(members[1].user_id, "qa");
    assert_eq!(members[1].role, SystemMemberRole::Manager);
}

#[test]
fn system_member_roles_are_deny_by_default_for_actions() {
    let viewer = SystemMemberRole::Viewer;
    let manager = SystemMemberRole::Manager;
    let owner = SystemMemberRole::Owner;

    assert!(owner.allows(SystemAction::ManageAccess));
    assert!(manager.allows(SystemAction::ManageEnvironments));
    assert!(manager.allows(SystemAction::TriggerRun));
    assert!(viewer.allows(SystemAction::ViewSystem));

    assert!(!viewer.allows(SystemAction::TriggerRun));
    assert!(!viewer.allows(SystemAction::EditFlow));
    assert!(!manager.allows(SystemAction::ManageAccess));
}

#[test]
fn system_member_ownership_guards_require_initial_owner_and_keep_final_owner() {
    assert!(validate_initial_owner("owner", "owner", &SystemMemberRole::Owner).is_ok());
    assert!(matches!(
        validate_initial_owner("owner", "member", &SystemMemberRole::Owner),
        Err(ApiError::Forbidden)
    ));
    assert!(matches!(
        validate_initial_owner("owner", "owner", &SystemMemberRole::Manager),
        Err(ApiError::Forbidden)
    ));

    assert!(is_final_owner_removal("owner", "owner", 1));
    assert!(!is_final_owner_removal("owner", "member", 1));
    assert!(!is_final_owner_removal("owner", "owner", 2));
}

#[test]
fn stored_members_authorize_system_actions_by_user_and_system() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    seed_system(&mut db, MARKETING_SYSTEM_ID, "Marketing");
    seed_system(&mut db, BILLING_SYSTEM_ID, "Billing");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: MARKETING_SYSTEM_ID.to_string(),
            user_id: "owner".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: MARKETING_SYSTEM_ID.to_string(),
            user_id: "viewer".to_string(),
            role: SystemMemberRole::Viewer,
        },
    )
    .expect("save viewer");

    assert!(authorize_system_member_for_test(
        &mut db,
        MARKETING_SYSTEM_ID,
        "owner",
        SystemAction::ManageAccess
    )
    .expect("owner authorized"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        MARKETING_SYSTEM_ID,
        "viewer",
        SystemAction::TriggerRun
    )
    .expect("viewer denied"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        BILLING_SYSTEM_ID,
        "owner",
        SystemAction::ViewSystem
    )
    .expect("cross-system denied"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        MARKETING_SYSTEM_ID,
        "stranger",
        SystemAction::ViewSystem
    )
    .expect("stranger denied"));
}

fn seed_system(db: &mut postgres::Client, system_id: &str, name: &str) {
    let system_id = uuid::Uuid::parse_str(system_id).expect("system UUID");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &system_id,
            &name,
            &"workspace-main",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");
}

fn member_test_settings(artifacts_dir: PathBuf, auth_service_url: String) -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir,
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: Some("test".to_string()),
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url,
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    }
}

#[path = "api_system_members_endpoint_tests.rs"]
mod endpoint_tests;
