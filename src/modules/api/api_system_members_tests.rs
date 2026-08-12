use super::*;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use std::path::PathBuf;

#[test]
fn system_members_persist_roles_per_system() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");

    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "ofek".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "qa".to_string(),
            role: SystemMemberRole::Manager,
        },
    )
    .expect("save manager");

    let members = load_system_members_for_test(&mut db, "marketing").expect("load members");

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
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "owner".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: "marketing".to_string(),
            user_id: "viewer".to_string(),
            role: SystemMemberRole::Viewer,
        },
    )
    .expect("save viewer");

    assert!(authorize_system_member_for_test(
        &mut db,
        "marketing",
        "owner",
        SystemAction::ManageAccess
    )
    .expect("owner authorized"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        "marketing",
        "viewer",
        SystemAction::TriggerRun
    )
    .expect("viewer denied"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        "billing",
        "owner",
        SystemAction::ViewSystem
    )
    .expect("cross-system denied"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        "marketing",
        "stranger",
        SystemAction::ViewSystem
    )
    .expect("stranger denied"));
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

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::too_many_lines,
    reason = "the endpoint test documents the full local-membership authorization flow"
)]
async fn system_members_api_requires_owner_for_member_management() {
    use axum::{
        http::{header, HeaderMap, StatusCode},
        routing::post,
        Json, Router,
    };

    async fn verify(headers: HeaderMap) -> Result<Json<serde_json::Value>, StatusCode> {
        if headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok())
            != Some("registry-secret")
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        let user_id = match headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
        {
            Some("Bearer owner-token") => "ofek",
            Some("Bearer viewer-token") => "stakeholder",
            _ => return Err(StatusCode::UNAUTHORIZED),
        };
        Ok(Json(serde_json::json!({
            "user_id": user_id,
            "auth0_sub": format!("auth0|{user_id}"),
            "email": null,
            "email_verified": false,
            "workspace_ids": ["workspace-main"]
        })))
    }

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("mock Auth Service listener");
    let address = listener.local_addr().expect("mock Auth Service address");
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/v1/verify", post(verify)))
            .await
            .expect("mock Auth Service serves");
    });
    let auth_service_url = format!("http://{address}");
    let root =
        std::env::temp_dir().join(format!("fideslayer-system-members-{}", std::process::id()));
    let state = std::sync::Arc::new(tokio::task::block_in_place(|| {
        AppState::new(member_test_settings(
            root.join("artifacts"),
            auth_service_url,
        ))
        .expect("app state created")
    }));
    let no_headers = axum::http::HeaderMap::new();
    let unauthorized = list_system_members(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path("marketing".to_string()),
        no_headers,
    )
    .await
    .expect_err("missing principal denied");
    assert!(matches!(unauthorized, ApiError::Unauthorized));

    let owner_headers = auth_test_support::auth_headers("owner-token");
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

    let mut viewer_headers = auth_test_support::auth_headers("viewer-token");
    viewer_headers.insert(
        "x-fideslayer-user-id",
        "ofek".parse().expect("spoofed header value"),
    );
    let forbidden = upsert_system_member(
        axum::extract::State(std::sync::Arc::clone(&state)),
        axum::extract::Path(("marketing".to_string(), "qa".to_string())),
        viewer_headers,
        axum::Json(UpsertSystemMemberRequest {
            role: SystemMemberRole::Manager,
        }),
    )
    .await
    .expect_err("viewer cannot manage access");
    assert!(matches!(forbidden, ApiError::Forbidden));
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
    std::fs::remove_dir_all(root).expect("test root removed");
}
