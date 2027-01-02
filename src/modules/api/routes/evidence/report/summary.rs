use super::{
    artifact_summary_item, ArtifactRequirementLevel, EvidenceArtifactSummary, Value,
};

/// Projects the standard evidence artifacts, treating the flow as using a browser.
#[cfg(test)]
pub(crate) fn artifact_summary(
    artifacts: &[Value],
    failure: Option<&Value>,
) -> Vec<EvidenceArtifactSummary> {
    artifact_summary_for_flow(artifacts, failure, true)
}

/// Projects the standard evidence artifacts into their report-summary entries.
/// Browser slots are not applicable when the flow does not use a browser.
pub(crate) fn artifact_summary_for_flow(
    artifacts: &[Value],
    failure: Option<&Value>,
    uses_browser: bool,
) -> Vec<EvidenceArtifactSummary> {
    [
        (
            "trace",
            "Runtime trace",
            ArtifactRequirementLevel::Optional,
            "The bridge did not persist the full runtime trace.",
        ),
        (
            "log",
            "Agent log",
            ArtifactRequirementLevel::Conditional,
            "The manager did not persist the agent log tail.",
        ),
        (
            "playwright-trace",
            "Playwright trace",
            ArtifactRequirementLevel::Required,
            "No Playwright trace was captured for this run.",
        ),
        (
            "screenshot",
            "Screenshots",
            ArtifactRequirementLevel::Conditional,
            "No standalone screenshots were captured for this run.",
        ),
    ]
    .into_iter()
    .map(|(kind, label, requirement, fallback_reason)| {
        let applicable = uses_browser || !matches!(kind, "playwright-trace" | "screenshot");
        artifact_summary_item(
            artifacts,
            failure,
            kind,
            label,
            requirement,
            fallback_reason,
            applicable,
        )
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::super::item::flow_uses_browser;
    use super::super::EvidenceArtifactStatus;
    use super::*;
    use crate::modules::api::service::{EvidenceKind, EvidenceRequirement};

    fn item<'items>(
        summary: &'items [EvidenceArtifactSummary],
        kind: &str,
    ) -> &'items EvidenceArtifactSummary {
        summary
            .iter()
            .find(|item| item.kind == kind)
            .expect("summary item")
    }

    fn requirement(kind: EvidenceKind) -> EvidenceRequirement {
        EvidenceRequirement {
            step_key: "step".to_string(),
            kind,
        }
    }

    #[test]
    fn browser_slots_are_not_applicable_without_browser_steps() {
        let summary = artifact_summary_for_flow(&[], None, false);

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
    }

    #[test]
    fn browser_slots_stay_required_with_browser_steps() {
        let summary = artifact_summary_for_flow(&[], None, true);

        let playwright = item(&summary, "playwright-trace");
        assert_eq!(playwright.status, EvidenceArtifactStatus::Missing);
        assert_eq!(playwright.requirement, ArtifactRequirementLevel::Required);
        let screenshot = item(&summary, "screenshot");
        assert_eq!(screenshot.status, EvidenceArtifactStatus::Missing);
    }

    #[test]
    fn present_screenshot_is_ready_without_browser_steps() {
        let artifacts = vec![
            serde_json::json!({ "kind": "screenshot", "name": "home", "url": "/artifacts/run/screenshots/home.png" }),
        ];

        let summary = artifact_summary_for_flow(&artifacts, None, false);

        let screenshot = item(&summary, "screenshot");
        assert_eq!(screenshot.status, EvidenceArtifactStatus::Ready);
        assert!(screenshot.reason.is_none());
    }

    #[test]
    fn curl_only_instructions_do_not_use_browser() {
        assert!(!flow_uses_browser("Run curl against the health endpoint.", &[]));
    }

    #[test]
    fn http_request_without_api_word_uses_browser() {
        assert!(flow_uses_browser(
            "Send an http request to the health check.",
            &[]
        ));
    }

    #[test]
    fn http_word_in_capitals_request_uses_browser() {
        assert!(flow_uses_browser(
            "Send an HTTP request to the health check.",
            &[]
        ));
    }

    #[test]
    fn https_request_without_api_word_uses_browser() {
        assert!(flow_uses_browser(
            "Send an https request to the health check.",
            &[]
        ));
    }

    #[test]
    fn https_word_without_request_uses_browser() {
        assert!(flow_uses_browser("Confirm the https lock icon appears in the header", &[]));
    }

    #[test]
    fn http_url_instructions_use_browser() {
        assert!(flow_uses_browser("Fetch http://example.com/status and read the heading.", &[]));
    }

    #[test]
    fn https_url_instructions_with_browser_word_use_browser() {
        assert!(flow_uses_browser("Open https://example.com/status and click Save", &[]));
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
    fn flow_call_with_trailing_dot_uses_browser() {
        assert!(flow_uses_browser("Run /login-email-otp. Then curl the api", &[]));
    }

    #[test]
    fn instructions_without_api_signal_use_browser() {
        assert!(flow_uses_browser("Verify checkout", &[]));
        assert!(flow_uses_browser("Create an account", &[]));
    }

    #[test]
    fn https_url_with_page_words_uses_browser() {
        assert!(flow_uses_browser(
            "Open https://app.example.com/dashboard and check the invoice list",
            &[]
        ));
        assert!(flow_uses_browser("Sign in and submit the form", &[]));
    }

    #[test]
    fn api_in_prose_uses_browser() {
        assert!(flow_uses_browser("Verify the account in the API docs site", &[]));
    }

    #[test]
    fn curl_with_https_url_does_not_use_browser() {
        assert!(!flow_uses_browser(
            "curl https://example.com/health and check the endpoint",
            &[]
        ));
    }

    #[test]
    fn api_only_list_call_does_not_use_browser() {
        assert!(!flow_uses_browser(
            "Call the paginated list endpoint with curl",
            &[]
        ));
    }
}
