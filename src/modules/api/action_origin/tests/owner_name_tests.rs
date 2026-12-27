#[test]
fn an_agent_review_without_a_name_takes_the_owners_name_from_the_workspace() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-2");
    origin(&mut db, ("run", "run-1"), "mcp", None, "t1");
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t2");
    origin(&mut db, ("run", "run-2"), "ui", Some("Dana K."), "t0");
    assert_eq!(owner_of(&mut db, "run-1").as_deref(), Some("Dana K."));
}

#[test]
fn the_latest_name_of_the_same_owner_wins() {
    let mut db = migrated();
    for run in ["run-1", "run-2", "run-3", "r4"] {
        seed_run(&mut db, WORKSPACE, SYSTEM, run);
    }
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t9");
    origin(&mut db, ("run", "run-2"), "ui", Some("Old"), "t0");
    origin(&mut db, ("run", "run-3"), "ui", Some("New"), "t1");
    origin_as(&mut db, ("run", "r4"), "ui", "other", Some("Them"), "t5");
    assert_eq!(owner_of(&mut db, "run-1").as_deref(), Some("New"));
}

#[test]
fn the_review_own_name_wins_over_another_record() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-2");
    origin(&mut db, ("run_review", "run-1"), "mcp", Some("Own"), "t2");
    origin(&mut db, ("run", "run-2"), "ui", Some("Other"), "t3");
    assert_eq!(owner_of(&mut db, "run-1").as_deref(), Some("Own"));
}

#[test]
fn a_name_only_in_another_workspace_stays_null() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    seed_run(&mut db, "ws-other", OTHER_SYSTEM, "run-2");
    seed_report(&mut db, OTHER_SYSTEM, "report-2");
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t2");
    origin(&mut db, ("run", "run-2"), "ui", Some("Leaked"), "t3");
    origin(&mut db, ("report", "report-2"), "ui", Some("Leaked"), "t4");
    assert_eq!(owner_of(&mut db, "run-1"), None);
}

#[test]
fn the_legacy_unassigned_workspace_shares_no_name() {
    let mut db = migrated();
    seed_run(&mut db, "legacy-unassigned", OTHER_SYSTEM, "run-1");
    seed_run(&mut db, "legacy-unassigned", OTHER_SYSTEM, "run-2");
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t2");
    origin(&mut db, ("run", "run-2"), "ui", Some("Legacy"), "t3");
    assert_eq!(owner_of(&mut db, "run-1"), None);
}

#[test]
fn a_name_sent_on_a_report_of_the_workspace_is_used() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    seed_report(&mut db, SYSTEM, "report-1");
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t2");
    origin(&mut db, ("report", "report-1"), "ui", Some("Report"), "t3");
    assert_eq!(owner_of(&mut db, "run-1").as_deref(), Some("Report"));
}

#[test]
fn soft_deleted_runs_and_systems_still_supply_the_name() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-2");
    soft_delete(&mut db, SYSTEM, "run-2");
    origin(&mut db, ("run_review", "run-1"), "mcp", None, "t2");
    origin(&mut db, ("run", "run-2"), "ui", Some("Gone"), "t3");
    assert_eq!(owner_of(&mut db, "run-1").as_deref(), Some("Gone"));
}

#[test]
fn a_person_review_and_an_agent_start_get_no_fallback_name() {
    let mut db = migrated();
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-1");
    seed_run(&mut db, WORKSPACE, SYSTEM, "run-2");
    origin(&mut db, ("run", "run-1"), "mcp", None, "t1");
    origin(&mut db, ("run_review", "run-1"), "ui", None, "t2");
    origin(&mut db, ("run", "run-2"), "ui", Some("Dana K."), "t0");
    let (start, review) = actors(&mut db, "run-1");
    assert_eq!(start.and_then(|actor| actor.subject_name), None);
    assert_eq!(review.and_then(|actor| actor.subject_name), None);
}
