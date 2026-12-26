//! Maps the plan of a commit to coverage rows and to the verdict "not covered".
use super::status::{severity, Verdict};
use crate::modules::api::service::{
    CoverageItem, CoverageStatus, PlanArea, PlanDecision, Run, RunPlan,
};

/// The newest Run of one Flow for the commit, with its verdict.
pub(super) type Checked = (Run, Verdict);

/// Builds one coverage row per planned area.
pub(super) fn evaluate(plan: &RunPlan, runs: &[Checked]) -> Vec<CoverageItem> {
    plan.areas.iter().map(|area| item(area, runs)).collect()
}

/// Judges one area: only a passing Run with evidence checks it.
fn item(area: &PlanArea, runs: &[Checked]) -> CoverageItem {
    let found = area
        .flow_id
        .as_deref()
        .and_then(|flow| runs.iter().find(|(run, _)| run.flow_id == flow));
    let status = match (area.decision, found) {
        (PlanDecision::NotApplicable, _) => CoverageStatus::NotApplicable,
        (_, Some((run, Verdict::Approved))) if !matches!(run.evidence_strength.as_deref(), Some("weaker" | "none")) => {
            CoverageStatus::Checked
        }
        (_, Some((_, Verdict::Failed | Verdict::Rejected))) => CoverageStatus::Failed,
        _ => CoverageStatus::NotChecked,
    };
    let run = found.map(|(run, _)| run);
    CoverageItem {
        area_id: area.id.clone(),
        kind: area.kind,
        title: area.title.clone(),
        files: area.files.clone(),
        flow_id: area.flow_id.clone(),
        checker: area.flow_name.clone(),
        status,
        run_id: run.map(|run| run.id.clone()),
        evidence_refs: run.map(refs).unwrap_or_default(),
        evidence_strength: run.and_then(|run| run.evidence_strength.clone()),
    }
}

/// Collects the evidence references of every step.
fn refs(run: &Run) -> Vec<String> {
    let steps = run.steps.iter().flatten();
    steps.flat_map(|step| step.evidence.iter().cloned()).collect()
}

/// True when every row is checked or not applicable.
pub(super) fn complete(items: &[CoverageItem]) -> bool {
    items
        .iter()
        .all(|item| matches!(item.status, CoverageStatus::Checked | CoverageStatus::NotApplicable))
}

/// Lowers an approved or pending verdict to "not covered" when coverage is incomplete.
/// A row without a Flow, or any row once the Runs passed, makes the commit No Go.
pub(super) fn verdict(current: Verdict, items: &[CoverageItem]) -> Verdict {
    if complete(items) || severity(current) >= severity(Verdict::NotCovered) {
        return current;
    }
    let uncovered = items.iter().any(|item| {
        item.status == CoverageStatus::NotChecked && item.run_id.is_none()
    });
    if uncovered || current == Verdict::Approved {
        Verdict::NotCovered
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::api::service::{ChangeKind, PlanStatus, RunStatus, RunTrigger};

    fn run_with(strength: &str) -> Run {
        Run {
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
            created_at: "2026-12-20T00:00:00Z".to_string(),
            finished_at: None,
            reviewed_at: None,
            reviewer_kind: None,
            archived_at: None,
            deleted_at: None,
            trigger: RunTrigger::Manual,
            environment: None,
            execution_target: None,
            steps: None,
            evidence_strength: Some(strength.to_string()),
            agent_summary_spans: None,
            usage: None,
        }
    }

    fn status_for(strength: &str) -> CoverageStatus {
        let area = PlanArea {
            id: "a1".to_string(),
            kind: ChangeKind::Code,
            title: "Code".to_string(),
            files: Vec::new(),
            flow_id: Some("flow-1".to_string()),
            artifacts: Vec::new(),
            flow_name: None,
            decision: PlanDecision::Covered,
            not_applicable_reason: None,
            proposed_flow: None,
        };
        let plan = RunPlan {
            status: PlanStatus::Approved,
            approved_by_kind: None,
            created_at: String::new(),
            areas: vec![area],
        };
        evaluate(&plan, &[(run_with(strength), Verdict::Approved)]).remove(0).status
    }

    #[test]
    fn a_none_or_weaker_run_does_not_count_as_checked() {
        assert_eq!(status_for("none"), CoverageStatus::NotChecked);
        assert_eq!(status_for("weaker"), CoverageStatus::NotChecked);
        assert_eq!(status_for("standard"), CoverageStatus::Checked);
    }
}
