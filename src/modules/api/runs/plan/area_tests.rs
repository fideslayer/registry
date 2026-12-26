use crate::modules::api::service::runs_lifecycle_service::runs_plan_area::{
    accept, not_applicable, record_draft,
};
use crate::modules::api::service::{
    ApiError, ChangeKind, PlanArea, PlanDecision, PlannedArtifact, PlannedArtifactKind,
    ProposedFlowState,
};

fn uncovered() -> PlanArea {
    PlanArea {
        id: "area-1".to_string(),
        kind: ChangeKind::Email,
        title: "Invite email".to_string(),
        files: vec!["mail.html".to_string()],
        flow_id: None,
        artifacts: vec![PlannedArtifact {
            step_key: "render".to_string(),
            kind: PlannedArtifactKind::Screenshot,
            title: "Invite email".to_string(),
        }],
        flow_name: None,
        decision: PlanDecision::Uncovered,
        not_applicable_reason: None,
        proposed_flow: None,
    }
}

#[test]
fn draft_then_accept_covers_the_area() {
    let mut area = uncovered();
    assert!(accept(&mut area).is_err(), "nothing to accept yet");
    record_draft(&mut area, "f1".to_string(), "Email renders".to_string()).expect("draft");
    assert_eq!(
        area.proposed_flow.as_ref().map(|flow| flow.state),
        Some(ProposedFlowState::Draft)
    );
    accept(&mut area).expect("accept");
    assert_eq!(area.decision, PlanDecision::Covered);
    assert_eq!(area.flow_id.as_deref(), Some("f1"));
    assert!(matches!(
        record_draft(&mut area, "f2".to_string(), "x".to_string()),
        Err(ApiError::Conflict(_))
    ));
}

#[test]
fn not_applicable_needs_a_reason_and_an_uncovered_area() {
    let mut area = uncovered();
    assert!(not_applicable(&mut area, "  ").is_err());
    not_applicable(&mut area, " docs only ").expect("recorded");
    assert_eq!(area.decision, PlanDecision::NotApplicable);
    assert_eq!(area.not_applicable_reason.as_deref(), Some("docs only"));
    assert!(not_applicable(&mut area, "again").is_err());
}

#[test]
fn a_second_draft_while_one_is_pending_conflicts_and_keeps_the_first() {
    let mut area = uncovered();
    record_draft(&mut area, "f1".to_string(), "Email renders".to_string()).expect("draft");
    let second = record_draft(&mut area, "f2".to_string(), "Other".to_string());
    assert!(
        matches!(&second, Err(ApiError::Conflict(message)) if message == "the area already has a draft Flow"),
        "{second:?}"
    );
    assert_eq!(
        area.proposed_flow
            .as_ref()
            .map(|flow| flow.flow_id.as_str()),
        Some("f1")
    );
}
