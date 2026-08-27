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
