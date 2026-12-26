use crate::modules::api::service::{ChangeKind, PlanArea, PlanDecision, PlanStatus, RunPlan};

/// A saved plan with one covered area.
pub(crate) fn one_area_plan() -> RunPlan {
    RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: Some("agent".to_string()),
        created_at: "2026-12-17T00:00:00Z".to_string(),
        areas: vec![PlanArea {
            id: "area-1".to_string(),
            kind: ChangeKind::Code,
            title: "Code".to_string(),
            files: vec!["src/lib.rs".to_string()],
            flow_id: Some("flow-1".to_string()),
            artifacts: Vec::new(),
            flow_name: Some("Gates".to_string()),
            decision: PlanDecision::Covered,
            not_applicable_reason: None,
            proposed_flow: None,
        }],
    }
}
