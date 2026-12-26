use super::*;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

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
        head_sha: SHA.to_string(),
        run_id: "run-1".to_string(),
        verdict: Verdict::Rejected,
        approval: PrGateApproval::AgentResult,
        run_url: run_url.map(str::to_string),
    }
}

#[test]
fn check_run_body_names_the_action_job_and_commit() {
    let body = check_run_body(&pending_check(None));
    assert_eq!(body["name"], "validation");
    assert_eq!(body["head_sha"], SHA);
    assert_eq!(body["conclusion"], "failure");
    assert_eq!(body["external_id"], "run-1");
}

#[test]
fn check_run_body_without_run_url_has_no_link() {
    let body = check_run_body(&pending_check(None));
    assert!(body.get("details_url").is_none());
}

#[test]
fn check_run_body_with_run_url_links_the_run() {
    let url = "https://app.example.com/runs/run-1";
    let body = check_run_body(&pending_check(Some(url)));
    assert_eq!(body["details_url"], url);
}

#[test]
fn no_run_body_asks_the_agent_to_create_a_run() {
    let body = no_run_check_body("owner/name", SHA, PrGateApproval::AgentResult, None);
    assert_eq!(body["name"], "validation");
    assert_eq!(body["head_sha"], SHA);
    assert_eq!(body["status"], "completed");
    assert_eq!(body["conclusion"], "failure");
    assert_eq!(body["output"]["title"], "FidesLayer: no run");
    let summary = body["output"]["summary"].as_str().unwrap();
    assert!(summary.starts_with(&format!(
        "No FidesLayer run checked this commit yet (owner/name@{SHA})."
    )));
    assert!(!summary.contains("create_run_for_flow"));
    let text = body["output"]["text"].as_str().unwrap();
    assert!(text.contains("create_run_for_flow"));
    assert!(text.contains("submit_run_result"));
    assert!(text.contains("create_flow_after_discovery"));
    assert!(text.contains("update_flow"));
    assert!(text.contains("/flow:<flow-name>"));
    assert!(text.contains("call `list_flows` again"));
    assert!(text.contains("`selected_flows`"));
    assert!(text.contains("on its own line"));
    assert!(text.contains("https://docs.fideslayer.com/flow-composition/"));
    assert!(body.get("details_url").is_none());
}

#[test]
fn no_run_body_links_the_no_run_page_when_set() {
    let url = "https://app.example.com";
    let body = no_run_check_body("owner/name", "abc", PrGateApproval::AgentResult, Some(url));
    assert_eq!(body["details_url"], url);
    assert!(body["output"]["summary"].as_str().unwrap_or_default().contains(url));
    let summary = body["output"]["summary"].as_str().unwrap();
    assert!(summary.ends_with(&format!("Open the NO RUN page: {url}")));
}

#[test]
fn no_run_body_has_no_page_link_without_a_url() {
    let body = no_run_check_body("owner/name", "abc", PrGateApproval::AgentResult, None);
    assert!(!body["output"]["summary"]
        .as_str()
        .unwrap()
        .contains("NO RUN page"));
}

#[test]
fn enforcement_off_body_links_the_enforcement_page_when_set() {
    let url = "https://app.example.com/systems/sys-1/enforcement-off?repository=owner%2Fname&pr=7&sha=abc";
    let body = enforcement_off_check_body(SHA, Some(url));
    assert_eq!(body["details_url"], url);
    assert_eq!(body["conclusion"], "success");
}
