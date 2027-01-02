//! Counts the flows and the evidence of one pull request for the gate verdict.
use super::coverage::Checked;
use super::status::Verdict;
use super::PrValidation;
use crate::modules::api::service::runs_lifecycle_service::evidence_check::satisfies;
use crate::modules::api::service::{EvidenceRequirement, PlanDecision, RunPlan};

/// Flows of this pull request: the flows of the planned areas, or the flows checked when there is no plan.
pub(super) fn flow_ids(plan: Option<&RunPlan>, checked: &[Checked]) -> Vec<String> {
    let mut ids: Vec<String> = plan.map_or_else(
        || checked.iter().map(|(run, _)| run.flow_id.clone()).collect(),
        |plan| {
            plan.areas
                .iter()
                .filter(|area| area.decision != PlanDecision::NotApplicable)
                .filter_map(|area| area.flow_id.clone())
                .collect()
        },
    );
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Fills the four counts. `flows` pairs each flow with the evidence it requires.
pub(super) fn fill(validation: &mut PrValidation, flows: &[(String, Vec<EvidenceRequirement>)], checked: &[Checked]) {
    let (mut passed, mut satisfied, mut required): (u32, u32, u32) = (0, 0, 0);
    for (flow_id, needs) in flows {
        // Only the newest Run of a Flow counts, and `checked` holds exactly that Run.
        let newest = checked.iter().find(|(run, _)| &run.flow_id == flow_id);
        let steps = newest.and_then(|(run, _)| run.steps.as_deref()).unwrap_or_default();
        passed += u32::from(newest.is_some_and(|(_, verdict)| *verdict == Verdict::Approved));
        required += u32::try_from(needs.len()).unwrap_or(u32::MAX);
        satisfied += u32::try_from(needs.iter().filter(|need| satisfies(steps, need)).count()).unwrap_or(u32::MAX);
    }
    validation.flows_passed = passed;
    validation.flows_total = u32::try_from(flows.len()).unwrap_or(u32::MAX);
    validation.evidence_satisfied = satisfied;
    validation.evidence_required = required;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::api::service::{EvidenceKind, Run, RunStatus, RunStepResult, RunTrigger, StepStatus};

    fn run(flow_id: &str, steps: Vec<RunStepResult>) -> Run {
        Run {
            id: format!("run-{flow_id}"),
            flow_id: flow_id.to_string(),
            status: RunStatus::Done,
            confidence: None,
            agent_result: None,
            agent_summary: None,
            report: None,
            report_answers: None,
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: "2026-12-20T00:00:00Z".to_string(),
            finished_at: None,
            reviewed_at: None,
            reviewer_kind: None,
            archived_at: None,
            deleted_at: None,
            trigger: RunTrigger::Manual,
            environment: None,
            execution_target: None,
            steps: Some(steps),
            evidence_strength: None,
            agent_summary_spans: None,
            usage: None,
        }
    }

    fn screenshot_step(key: &str) -> RunStepResult {
        RunStepResult {
            key: key.to_string(),
            status: StepStatus::Passed,
            duration_ms: None,
            note: None,
            evidence: vec!["shot".to_string()],
            evidence_kinds: vec![EvidenceKind::Screenshot],
        }
    }

    fn need(step_key: &str, kind: EvidenceKind) -> EvidenceRequirement {
        EvidenceRequirement { step_key: step_key.to_string(), kind }
    }

    #[test]
    fn counts_approved_and_no_go_flows_and_their_evidence() {
        let flows = [
            ("flow-a".to_string(), vec![need("render", EvidenceKind::Screenshot)]),
            (
                "flow-b".to_string(),
                vec![need("render", EvidenceKind::Screenshot), need("build", EvidenceKind::BuildLog)],
            ),
        ];
        let checked = [
            (run("flow-a", vec![screenshot_step("render")]), Verdict::Approved),
            (run("flow-b", vec![screenshot_step("render")]), Verdict::Failed),
        ];
        let mut validation = PrValidation::not_applicable(String::new());
        fill(&mut validation, &flows, &checked);
        assert_eq!(
            (validation.flows_passed, validation.flows_total, validation.evidence_satisfied, validation.evidence_required),
            (1, 2, 2, 3)
        );
    }
}
