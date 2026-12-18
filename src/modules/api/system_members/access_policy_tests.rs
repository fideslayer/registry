use super::*;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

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
