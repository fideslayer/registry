use super::*;

#[test]
fn verdicts_map_to_check_status_and_conclusion() {
    assert_eq!(check_state(Verdict::Pending), ("in_progress", None));
    assert_eq!(
        check_state(Verdict::Approved),
        ("completed", Some("success"))
    );
    assert_eq!(check_state(Verdict::Failed), ("completed", Some("failure")));
}

fn pending_check(run_url: Option<&str>) -> PendingCheck {
    PendingCheck {
        repository: "owner/name".to_string(),
        repository_id: 1,
        head_sha: "0123456789abcdef0123456789abcdef01234567".to_string(),
        run_id: "run-1".to_string(),
        verdict: Verdict::Rejected,
        run_url: run_url.map(str::to_string),
    }
}

#[test]
fn check_run_body_names_the_action_job_and_commit() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let body = check_run_body(&pending_check(None));
    assert_eq!(body["name"], "validation");
    assert_eq!(body["head_sha"], sha);
    assert_eq!(body["conclusion"], "failure");
    assert_eq!(body["external_id"], "run-1");
}

#[test]
fn check_run_body_without_run_url_has_no_link() {
    let body = check_run_body(&pending_check(None));
    assert!(body.get("details_url").is_none());
    assert_eq!(
        body["output"]["summary"],
        "FidesLayer run run-1 is rejected."
    );
}

#[test]
fn check_run_body_with_run_url_links_the_run() {
    let url = "https://app.example.com/runs/run-1";
    let body = check_run_body(&pending_check(Some(url)));
    assert_eq!(body["details_url"], url);
    assert_eq!(
        body["output"]["summary"],
        "FidesLayer run run-1 is rejected.\nView the FidesLayer run: https://app.example.com/runs/run-1"
    );
}

#[test]
fn no_run_body_asks_the_agent_to_create_a_run() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let body = no_run_check_body("owner/name", sha);
    assert_eq!(body["name"], "validation");
    assert_eq!(body["head_sha"], sha);
    assert_eq!(body["status"], "completed");
    assert_eq!(body["conclusion"], "failure");
    assert_eq!(body["output"]["title"], "FidesLayer: no run");
    let summary = body["output"]["summary"].as_str().unwrap();
    assert!(summary.starts_with(&format!("No FidesLayer run for owner/name@{sha}. ")));
    assert!(summary.contains("create_run_for_flow"));
    assert!(summary.contains("submit_run_result"));
}

#[test]
fn approved_verdict_builds_a_passing_validation_check() {
    let check = PendingCheck {
        repository: "owner/name".to_string(),
        repository_id: 42,
        head_sha: "0123456789abcdef0123456789abcdef01234567".to_string(),
        run_id: "run-1".to_string(),
        verdict: Verdict::Approved,
        run_url: None,
    };
    let body = check_run_body(&check);
    assert_eq!(body["name"], "validation");
    assert_eq!(body["conclusion"], "success");
}
