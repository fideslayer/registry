use super::{check_requirements, strength};
use crate::modules::api::service::{
    ApiError, EvidenceKind, EvidenceRequirement, RunStepResult, StepStatus,
};

fn step(key: &str, evidence: &[&str], kinds: &[EvidenceKind]) -> RunStepResult {
    RunStepResult {
        key: key.to_string(),
        status: StepStatus::Passed,
        duration_ms: None,
        note: None,
        evidence: evidence.iter().map(|item| (*item).to_string()).collect(),
        evidence_kinds: kinds.to_vec(),
    }
}

fn need(key: &str, kind: EvidenceKind) -> EvidenceRequirement {
    EvidenceRequirement { step_key: key.to_string(), kind }
}

#[test]
fn visual_step_without_screenshot_is_rejected() {
    let required = [need("render", EvidenceKind::Screenshot)];
    let text_only = step("render", &["n1"], &[EvidenceKind::Text]);
    let error = check_requirements(&[text_only], &required).expect_err("rejected");
    assert!(matches!(error, ApiError::BadRequest(text) if text.contains("render") && text.contains("Screenshot")));
    let shot = step("render", &["s1"], &[EvidenceKind::Screenshot]);
    assert!(check_requirements(&[shot], &required).is_ok());
}

#[test]
fn text_requirement_accepts_a_note_and_other_steps_pass() {
    let required = [need("say", EvidenceKind::Text)];
    let mut noted = step("say", &[], &[]);
    noted.note = Some("done".to_string());
    assert!(check_requirements(&[noted], &required).is_ok());
    assert!(check_requirements(&[step("say", &[], &[])], &required).is_err());
    assert!(check_requirements(&[step("other", &[], &[])], &required).is_ok());
}

#[test]
fn strength_grades_strong_standard_and_weaker() {
    let shot = || step("a", &["s"], &[EvidenceKind::Screenshot]);
    let text = || step("b", &["n"], &[EvidenceKind::Text]);
    assert_eq!(strength(&[shot(), shot()]), "strong");
    assert_eq!(strength(&[shot(), text()]), "standard");
    assert_eq!(strength(&[text()]), "weaker");
    assert_eq!(strength(&[step("c", &[], &[])]), "none");
    let mut failed = step("c", &[], &[]);
    failed.status = StepStatus::Failed;
    assert_eq!(strength(&[failed]), "weaker");
    assert_eq!(strength(&[step("c", &["legacy"], &[])]), "standard");
}

#[test]
fn strength_needs_a_reference_for_a_declared_non_text_kind() {
    let bare = || step("a", &[], &[EvidenceKind::Screenshot]);
    let shot = || step("b", &["s"], &[EvidenceKind::Screenshot]);
    assert_eq!(strength(&[bare()]), "none");
    assert_eq!(strength(&[bare(), shot()]), "standard");
    assert_eq!(strength(&[shot(), step("c", &["legacy"], &[])]), "standard");
}

#[test]
fn note_only_step_meets_a_text_requirement_and_is_not_none() {
    let mut noted = step("say", &[], &[]);
    noted.note = Some("done".to_string());
    assert!(check_requirements(std::slice::from_ref(&noted), &[need("say", EvidenceKind::Text)]).is_ok());
    assert_eq!(strength(&[noted]), "weaker");
    let mut blank = step("say", &[], &[]);
    blank.note = Some("  ".to_string());
    assert_eq!(strength(&[blank]), "none");
}

#[test]
fn http_exchange_counts_as_strong_evidence() {
    let call = || step("api", &["req-1"], &[EvidenceKind::HttpExchange]);
    assert_eq!(strength(&[call(), call()]), "strong");
}
