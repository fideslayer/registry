use super::{classify, Facts};
use crate::modules::api::service::run_types::{PlanArea, PlanStatus};
use crate::modules::api::service::{ChangeKind, PlanDecision, RunPlan};
use crate::modules::api::service::miss_cause::MissCause;

fn plan(decision: PlanDecision, flow: Option<&str>) -> RunPlan {
    let area = PlanArea {
        id: "a1".to_string(),
        kind: ChangeKind::Email,
        title: "Email".to_string(),
        files: vec!["mail.html".to_string()],
        flow_id: flow.map(str::to_string),
        artifacts: Vec::new(),
        flow_name: None,
        decision,
        not_applicable_reason: None,
        proposed_flow: None,
    };
    RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: None,
        created_at: String::new(),
        areas: vec![area],
    }
}

fn facts(plan: Option<&RunPlan>) -> Facts<'_> {
    Facts { plan, same_target: false, flow_for_kind: false, strength: None, has_evidence: true }
}

#[test]
fn no_plan_and_no_flow_is_no_flow() {
    let got = classify(ChangeKind::Email, &facts(None));
    assert_eq!(got, Some(MissCause::NoFlow));
}

#[test]
fn no_plan_with_a_tagged_flow_is_plan_skipped() {
    let got = classify(ChangeKind::Email, &Facts { flow_for_kind: true, ..facts(None) });
    assert_eq!(got, Some(MissCause::PlanSkippedArea));
}

#[test]
fn plan_without_the_area_hits_only_the_same_target() {
    let mut other = plan(PlanDecision::Covered, Some("f"));
    other.areas[0].kind = ChangeKind::Code;
    assert_eq!(classify(ChangeKind::Email, &facts(Some(&other))), None);
    let same = Facts { same_target: true, flow_for_kind: true, ..facts(Some(&other)) };
    assert_eq!(classify(ChangeKind::Email, &same), Some(MissCause::PlanSkippedArea));
}

#[test]
fn uncovered_area_is_no_flow() {
    let uncovered = plan(PlanDecision::Uncovered, None);
    assert_eq!(classify(ChangeKind::Email, &facts(Some(&uncovered))), Some(MissCause::NoFlow));
}

#[test]
fn covered_area_splits_by_evidence() {
    let covered = plan(PlanDecision::Covered, Some("f"));
    let none = Facts { has_evidence: false, ..facts(Some(&covered)) };
    assert_eq!(classify(ChangeKind::Email, &none), Some(MissCause::ReviewerPassedWithoutEvidence));
    let weak = Facts { strength: Some("weaker"), ..facts(Some(&covered)) };
    assert_eq!(classify(ChangeKind::Email, &weak), Some(MissCause::WeakEvidence));
    assert_eq!(classify(ChangeKind::Email, &facts(Some(&covered))), Some(MissCause::CheckBlind));
}

#[test]
fn none_strength_is_a_pass_without_evidence_even_with_references() {
    let covered = plan(PlanDecision::Covered, Some("f"));
    let none = Facts { strength: Some("none"), ..facts(Some(&covered)) };
    assert_eq!(classify(ChangeKind::Email, &none), Some(MissCause::ReviewerPassedWithoutEvidence));
}
