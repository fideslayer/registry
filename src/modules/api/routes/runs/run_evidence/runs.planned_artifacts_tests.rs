use serde_json::json;

use super::*;
use crate::modules::api::service::PlannedArtifactKind;

fn step(status: StepStatus, evidence: &[&str]) -> RunStepResult {
    RunStepResult {
        key: "sign-in".to_string(),
        status,
        duration_ms: None,
        note: None,
        evidence: evidence.iter().map(ToString::to_string).collect(),
        evidence_kinds: Vec::new(),
    }
}

#[test]
fn a_planned_video_needs_a_passed_step_that_cites_a_matching_upload() {
    let need = PlannedArtifact {
        step_key: "sign-in".to_string(),
        kind: PlannedArtifactKind::Video,
        title: "Sign in".to_string(),
    };
    let check = |steps: &[RunStepResult], kind: &str, name: &str| {
        let uploads = [json!({"kind": kind, "name": name, "url": "/artifacts/a.webm"})];
        require_planned("run-1", &[&need], steps, &uploads)
    };
    let cited = [step(StepStatus::Passed, &["/artifacts/a.webm"])];
    assert!(check(&cited, "video", "Sign in").is_ok());
    assert!(check(&cited, "screenshot", "Sign in").is_err());
    assert!(check(&cited, "video", "Other").is_err());
    assert!(check(&[step(StepStatus::Passed, &[])], "video", "Sign in").is_err());
    assert!(check(&[], "video", "Sign in").is_err());
    assert!(check(&[step(StepStatus::Skipped, &[])], "video", "Sign in").is_err());
    assert!(check(&[step(StepStatus::Failed, &[])], "video", "Sign in").is_ok());
}
