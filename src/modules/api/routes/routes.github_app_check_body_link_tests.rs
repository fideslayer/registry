use super::*;

#[test]
fn no_run_body_has_no_page_link_without_a_url() {
    let body = no_run_check_body("owner/name", "abc", PrGateApproval::AgentResult, None);
    assert!(!body["output"]["summary"]
        .as_str()
        .unwrap()
        .contains("NO RUN page"));
}
