use super::*;

fn item<'items>(
    summary: &'items [EvidenceArtifactSummary],
    kind: &str,
) -> &'items EvidenceArtifactSummary {
    summary
        .iter()
        .find(|item| item.kind == kind)
        .expect("summary item")
}

#[test]
fn browser_slots_are_not_applicable_without_browser_steps() {
    let summary = artifact_summary(&[], None, false);

    for kind in ["playwright-trace", "screenshot"] {
        let slot = item(&summary, kind);
        assert_eq!(slot.status, EvidenceArtifactStatus::NotApplicable);
        assert_eq!(
            slot.reason.as_deref(),
            Some("This flow has no browser steps.")
        );
    }
    let trace = item(&summary, "trace");
    assert_eq!(trace.status, EvidenceArtifactStatus::Missing);
    assert_eq!(trace.requirement, ArtifactRequirementLevel::Optional);
    let log = item(&summary, "log");
    assert_eq!(log.status, EvidenceArtifactStatus::Missing);
    assert_eq!(log.requirement, ArtifactRequirementLevel::Conditional);
    assert_ne!(
        artifact_status(&[], &summary),
        EvidenceArtifactStatus::Blocked
    );
}

#[test]
fn browser_slots_stay_required_with_browser_steps() {
    let summary = artifact_summary(&[], None, true);

    let playwright = item(&summary, "playwright-trace");
    assert_eq!(playwright.status, EvidenceArtifactStatus::Missing);
    assert_eq!(playwright.requirement, ArtifactRequirementLevel::Required);
    assert_eq!(
        artifact_status(&[], &summary),
        EvidenceArtifactStatus::Blocked
    );
}

#[test]
fn present_screenshot_is_ready_without_browser_steps() {
    let artifacts = vec![
        serde_json::json!({ "kind": "screenshot", "name": "home", "url": "/artifacts/run/screenshots/home.png" }),
    ];

    let summary = artifact_summary(&artifacts, None, false);

    let screenshot = item(&summary, "screenshot");
    assert_eq!(screenshot.status, EvidenceArtifactStatus::Ready);
    assert!(screenshot.reason.is_none());
}
