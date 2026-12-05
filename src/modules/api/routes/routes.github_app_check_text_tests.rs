use super::*;

#[test]
fn no_run_summary_tells_people_no_run_checked_the_commit() {
    assert_eq!(
        no_run_summary("owner/name", "abc"),
        "No FidesLayer run checked this commit yet (owner/name@abc). An AI agent must run the matching FidesLayer flows on this pull request."
    );
}
