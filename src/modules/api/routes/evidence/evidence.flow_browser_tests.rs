use super::*;

fn requirement(kind: EvidenceKind) -> EvidenceRequirement {
    EvidenceRequirement {
        step_key: "step".to_string(),
        kind,
    }
}

#[test]
fn curl_only_instructions_do_not_use_browser() {
    assert!(!flow_uses_browser("Run curl against the health endpoint.", &[]));
}

#[test]
fn page_and_click_instructions_use_browser() {
    assert!(flow_uses_browser("Open the page and click Save", &[]));
}

#[test]
fn screenshot_requirement_uses_browser() {
    assert!(flow_uses_browser(
        "Run curl against the health endpoint.",
        &[requirement(EvidenceKind::Screenshot)]
    ));
}

#[test]
fn flow_call_uses_browser() {
    assert!(flow_uses_browser("/login-email-otp then curl", &[]));
}

#[test]
fn paginated_list_does_not_use_browser() {
    assert!(!flow_uses_browser("paginated list", &[]));
}
