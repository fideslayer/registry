use super::*;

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
