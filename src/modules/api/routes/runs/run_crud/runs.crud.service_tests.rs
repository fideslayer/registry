use super::{apply_update, Run, UpdateRunRequest};
use crate::modules::api::service::RunTrigger;
use crate::modules::api::service::{ReviewDecision, ReviewerKind, RunStatus};

#[test]
fn update_changes_only_human_review_fields() {
    let mut run = Run {
        id: "run-1".to_string(),
        flow_id: "flow-1".to_string(),
        status: RunStatus::Done,
        confidence: Some(0.8),
        agent_result: Some(0.8),
        agent_summary: Some("completed".to_string()),
        report: Some("report".to_string()),
        report_answers: None,
        blocked_bucket: None,
        review_decision: None,
        review_note: None,
        created_at: "2026-08-17T00:00:00Z".to_string(),
        finished_at: Some("2026-08-17T00:01:00Z".to_string()),
        reviewed_at: None,
        reviewer_kind: None,
        archived_at: None,
        deleted_at: None,
        trigger: RunTrigger::Manual,
        environment: None,
        execution_target: None,
        steps: None,
        evidence_strength: None,
        agent_summary_spans: None,
        usage: None,
    };

    apply_update(
        &mut run,
        UpdateRunRequest {
            review_decision: Some(ReviewDecision::Pass),
            review_note: Some("Reviewed by release owner".to_string()),
        },
    );

    assert_eq!(run.review_decision, Some(ReviewDecision::Pass));
    assert_eq!(
        run.review_note.as_deref(),
        Some("Reviewed by release owner")
    );
    assert!(run.reviewed_at.is_some());
    assert_eq!(run.status, RunStatus::Done);
    assert_eq!(run.deleted_at, None);
}

#[test]
fn put_review_records_agent_reviewer_kind() {
    let mut run = Run {
        id: "run-1".to_string(),
        flow_id: "flow-1".to_string(),
        status: RunStatus::Done,
        confidence: None,
        agent_result: None,
        agent_summary: None,
        report: None,
        report_answers: None,
        blocked_bucket: None,
        review_decision: None,
        review_note: None,
        created_at: "2026-08-17T00:00:00Z".to_string(),
        finished_at: None,
        reviewed_at: None,
        reviewer_kind: None,
        archived_at: None,
        deleted_at: None,
        trigger: RunTrigger::Manual,
        environment: None,
        execution_target: None,
        steps: None,
        evidence_strength: None,
        agent_summary_spans: None,
        usage: None,
    };
    apply_update(
        &mut run,
        UpdateRunRequest {
            review_decision: Some(ReviewDecision::Block),
            review_note: None,
        },
    );
    assert_eq!(run.review_decision, Some(ReviewDecision::Block));
    assert_eq!(run.reviewer_kind, Some(ReviewerKind::Agent));
}
