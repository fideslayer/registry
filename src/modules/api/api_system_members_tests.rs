use super::*;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use std::path::PathBuf;

#[test]
fn system_members_persist_roles_per_system() {
    let mut db = rusqlite::Connection::open_in_memory().expect("in-memory db");
    run_migrations_for_test(&mut db).expect("schema migration");

    save_system_member_for_test(
        &db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "ofek".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "qa".to_string(),
            role: SystemMemberRole::Manager,
        },
    )
    .expect("save manager");

    let members = load_system_members_for_test(&db, "marketing").expect("load members");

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
fn stored_members_authorize_system_actions_by_user_and_system() {
    let mut db = rusqlite::Connection::open_in_memory().expect("in-memory db");
    run_migrations_for_test(&mut db).expect("schema migration");
    save_system_member_for_test(
        &db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "owner".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "viewer".to_string(),
            role: SystemMemberRole::Viewer,
        },
    )
    .expect("save viewer");

    assert!(authorize_system_member_for_test(
        &db,
        "marketing",
        "owner",
        SystemAction::ManageAccess
    )
    .expect("owner authorized"));
    assert!(!authorize_system_member_for_test(
        &db,
        "marketing",
        "viewer",
        SystemAction::TriggerRun
    )
    .expect("viewer denied"));
    assert!(
        !authorize_system_member_for_test(&db, "billing", "owner", SystemAction::ViewSystem)
            .expect("cross-system denied")
    );
    assert!(!authorize_system_member_for_test(
        &db,
        "marketing",
        "stranger",
        SystemAction::ViewSystem
    )
    .expect("stranger denied"));
}

fn member_test_settings(database_path: PathBuf, artifacts_dir: PathBuf) -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_path,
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
        user_management: auth_test_support::auth_test_settings(),
        cors_allowed_origins: Vec::new(),
    }
}

#[tokio::test]
async fn system_members_api_requires_owner_for_member_management() {
    let root =
        std::env::temp_dir().join(format!("fideslayer-system-members-{}", std::process::id()));
    let state = std::sync::Arc::new(
        AppState::new(member_test_settings(
            root.join("api.sqlite3"),
            root.join("artifacts"),
        ))
        .expect("app state created"),
    );
    let no_headers = axum::http::HeaderMap::new();
    let unauthorized = list_system_members(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path("marketing".to_string()),
        no_headers,
    )
    .await
    .expect_err("missing principal denied");
    assert!(matches!(unauthorized, ApiError::Unauthorized));

    let owner_headers = auth_test_support::auth_headers(&auth_test_support::test_jwt(
        "ofek",
        auth_test_support::TEST_AUDIENCE,
        300,
    ));
    let owner = upsert_system_member(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path(("marketing".to_string(), "ofek".to_string())),
        owner_headers.clone(),
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Owner,
        }),
    )
    .await
    .expect("first owner bootstrapped")
    .0;
    assert_eq!(owner.role, SystemMemberRole::Owner);

    let viewer = upsert_system_member(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path(("marketing".to_string(), "stakeholder".to_string())),
        owner_headers,
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Viewer,
        }),
    )
    .await
    .expect("owner adds viewer")
    .0;
    assert_eq!(viewer.role, SystemMemberRole::Viewer);

    let mut viewer_headers = auth_test_support::auth_headers(&auth_test_support::test_jwt(
        "stakeholder",
        auth_test_support::TEST_AUDIENCE,
        300,
    ));
    viewer_headers.insert(
        "x-fideslayer-user-id",
        "ofek".parse().expect("spoofed header value"),
    );
    let forbidden = upsert_system_member(
        axum::extract::State(state),
        axum::extract::Path(("marketing".to_string(), "qa".to_string())),
        viewer_headers,
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Manager,
        }),
    )
    .await
    .expect_err("viewer cannot manage access");
    assert!(matches!(forbidden, ApiError::Forbidden));
    std::fs::remove_dir_all(root).expect("test root removed");
}
