use std::cmp::Ordering;

use serde_json::Value;

use super::{
    AgentOutcome, AgentPolicy, AgentRoleAssignment, BaselineSelection, ComparisonEvidenceLink,
    ComparisonKey, ComparisonRunSummary, ComparisonStatus, ComparisonVerdict, Flow,
    MeaningfulChange, ParallelismReview, ParallelismStatus, ParentReviewResult, ParentVerdict,
    RecommendedAction, Run, RunComparison, RunStatus, StoredRun,
};

/// Agent policy operation for the product API server.
pub(crate) fn agent_policy(flow: &Flow, run: &Run) -> AgentPolicy {
    let requested_agent_count = flow.agent_count.unwrap_or(2).max(1);
    let effective_agent_count = requested_agent_count.min(3);
    let parallelism_status = if effective_agent_count == 1 {
        ParallelismStatus::SingleAgent
    } else if requested_agent_count > effective_agent_count {
        ParallelismStatus::Degraded
    } else {
        ParallelismStatus::Complete
    };
    let degraded_reason = (requested_agent_count > effective_agent_count)
        .then(|| "agent_count_capped_at_three".to_string());

    AgentPolicy {
        requested_agent_count,
        effective_agent_count,
        roles: agent_roles(flow, run, effective_agent_count),
        parallelism_status,
        degraded_reason,
    }
}

/// Agent roles operation for the product API server.
fn agent_roles(flow: &Flow, run: &Run, count: u8) -> Vec<AgentRoleAssignment> {
    let defaults = ["primary_path", "challenge_edge", "artifact_audit"];
    let role_count = usize::from(count);
    (0..role_count)
        .map(|index| {
            let role = flow
                .agent_roles
                .as_ref()
                .and_then(|roles| roles.get(index))
                .filter(|role| !role.trim().is_empty())
                .map_or_else(|| defaults[index].to_string(), Clone::clone);
            AgentRoleAssignment {
                agent_run_id: format!("{}-{role}", run.id),
                mission: role_mission(&role).to_string(),
                role,
            }
        })
        .collect()
}

/// Role mission operation for the product API server.
fn role_mission(role: &str) -> &'static str {
    match role {
        "primary_path" => "Execute the core happy path and capture release evidence.",
        "challenge_edge" => "Probe obvious regressions, edge states, and contradictory evidence.",
        "artifact_audit" => {
            "Audit evidence completeness, links, console/network errors, and trace quality."
        }
        _ => "Execute the configured QA role and report concise evidence.",
    }
}

/// Run comparison operation for the product API server.
pub(crate) fn run_comparison(current: &StoredRun, all_runs: &[StoredRun]) -> RunComparison {
    let comparison_key = comparison_key(current);
    let baseline = all_runs
        .iter()
        .filter(|candidate| compatible_baseline(current, candidate, &comparison_key))
        .max_by_key(|candidate| candidate.run.finished_at.as_deref().unwrap_or(""));
    let Some(baseline) = baseline else {
        return inconclusive_comparison(current, comparison_key, "no_compatible_baseline");
    };
    let mut meaningful_changes = meaningful_changes(&baseline.run, &current.run);
    let report_questions_changed = report_question_keys(baseline.run.report_answers.as_ref())
        != report_question_keys(current.run.report_answers.as_ref());
    if report_questions_changed
        && !meaningful_changes
            .iter()
            .any(|change| change.change_type == "report_answers")
    {
        meaningful_changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report questions changed".to_string(),
            baseline: report_question_keys(baseline.run.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
            current: report_question_keys(current.run.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
        });
    }
    let verdict = comparison_verdict(&baseline.run, &current.run);
    let comparison_status = if report_questions_changed {
        ComparisonStatus::Partial
    } else if missing_evidence(current) || missing_evidence(baseline) {
        ComparisonStatus::Degraded
    } else {
        ComparisonStatus::Complete
    };
    let reason = match comparison_status {
        ComparisonStatus::Partial => Some("report_questions_changed".to_string()),
        ComparisonStatus::Degraded => Some("evidence_missing".to_string()),
        ComparisonStatus::Complete | ComparisonStatus::Inconclusive => None,
    };
    let recommended_action = recommended_action(&verdict, &comparison_status);
    RunComparison {
        verdict,
        current_run_id: current.run.id.clone(),
        baseline_run_id: Some(baseline.run.id.clone()),
        comparison_key,
        baseline_selection: BaselineSelection {
            strategy: "latest_completed_prior_same_comparison_key".to_string(),
            selected_completed_at: baseline.run.finished_at.clone(),
            reason: None,
        },
        baseline_run: Some(comparison_run_summary(baseline)),
        current_run: comparison_run_summary(current),
        meaningful_changes,
        evidence_links: evidence_links(current, Some(baseline)),
        recommended_action,
        comparison_status,
        reason,
    }
}

/// Inconclusive comparison operation for the product API server.
pub(crate) fn inconclusive_comparison(
    current: &StoredRun,
    comparison_key: ComparisonKey,
    reason: &str,
) -> RunComparison {
    RunComparison {
        verdict: ComparisonVerdict::Inconclusive,
        current_run_id: current.run.id.clone(),
        baseline_run_id: None,
        comparison_key,
        baseline_selection: BaselineSelection {
            strategy: "latest_completed_prior_same_comparison_key".to_string(),
            selected_completed_at: None,
            reason: Some(reason.to_string()),
        },
        baseline_run: None,
        current_run: comparison_run_summary(current),
        meaningful_changes: Vec::new(),
        evidence_links: evidence_links(current, None),
        recommended_action: RecommendedAction::ManualReview,
        comparison_status: ComparisonStatus::Inconclusive,
        reason: Some(reason.to_string()),
    }
}

/// Compatible baseline operation for the product API server.
fn compatible_baseline(
    current: &StoredRun,
    candidate: &StoredRun,
    comparison_key: &ComparisonKey,
) -> bool {
    candidate.run.id != current.run.id
        && candidate.run.finished_at.is_some()
        && current.run.finished_at.is_some()
        && candidate.run.finished_at < current.run.finished_at
        && matches!(
            candidate.run.status,
            RunStatus::Done | RunStatus::Failed | RunStatus::Blocked | RunStatus::Stopped
        )
        && comparison_key_matches(candidate, comparison_key)
}

/// Comparison key operation for the product API server.
pub(crate) fn comparison_key(stored: &StoredRun) -> ComparisonKey {
    ComparisonKey {
        flow_id: stored.run.flow_id.clone(),
        flow_version: report_question_keys(stored.run.report_answers.as_ref())
            .map(|keys| keys.join("|"))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "unversioned".to_string()),
        environment_key: "default".to_string(),
    }
}

/// Comparison key matches operation for the product API server.
pub(crate) fn comparison_key_matches(stored: &StoredRun, key: &ComparisonKey) -> bool {
    let candidate_key = comparison_key(stored);
    candidate_key.flow_id == key.flow_id && candidate_key.environment_key == key.environment_key
}

/// Comparison run summary operation for the product API server.
fn comparison_run_summary(stored: &StoredRun) -> ComparisonRunSummary {
    ComparisonRunSummary {
        run_id: stored.run.id.clone(),
        status: stored.run.status,
        agent_result: stored.run.agent_result,
        environment_key: comparison_key(stored).environment_key,
        completed_at: stored.run.finished_at.clone(),
    }
}

/// Comparison verdict operation for the product API server.
fn comparison_verdict(baseline: &Run, current: &Run) -> ComparisonVerdict {
    if current.status == RunStatus::Done && baseline.status != RunStatus::Done {
        return ComparisonVerdict::Improved;
    }
    if current.status != RunStatus::Done && baseline.status == RunStatus::Done {
        return ComparisonVerdict::Regressed;
    }
    match (baseline.agent_result, current.agent_result) {
        (Some(base), Some(now)) => match now.partial_cmp(&base) {
            Some(Ordering::Greater) => ComparisonVerdict::Improved,
            Some(Ordering::Less) => ComparisonVerdict::Regressed,
            Some(Ordering::Equal) | None => ComparisonVerdict::Unchanged,
        },
        _ => ComparisonVerdict::Inconclusive,
    }
}

/// Meaningful changes operation for the product API server.
fn meaningful_changes(baseline: &Run, current: &Run) -> Vec<MeaningfulChange> {
    let mut changes = Vec::new();
    if baseline.status != current.status {
        changes.push(MeaningfulChange {
            change_type: "status".to_string(),
            label: "Run status changed".to_string(),
            baseline: Some(format!("{:?}", baseline.status).to_ascii_lowercase()),
            current: Some(format!("{:?}", current.status).to_ascii_lowercase()),
        });
    }
    if baseline.agent_result != current.agent_result {
        changes.push(MeaningfulChange {
            change_type: "agent_result".to_string(),
            label: "Agent score changed".to_string(),
            baseline: baseline.agent_result.map(|value| format!("{value:.2}")),
            current: current.agent_result.map(|value| format!("{value:.2}")),
        });
    }
    if baseline.report_answers != current.report_answers {
        changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report answers changed".to_string(),
            baseline: report_question_keys(baseline.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
            current: report_question_keys(current.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
        });
    }
    changes
}

/// Report question keys operation for the product API server.
fn report_question_keys(answers: Option<&Value>) -> Option<Vec<String>> {
    let mut keys = answers?.as_object()?.keys().cloned().collect::<Vec<_>>();
    keys.sort();
    Some(keys)
}

/// Missing evidence operation for the product API server.
const fn missing_evidence(stored: &StoredRun) -> bool {
    stored.manager_last_result.is_none() && stored.manager_current.is_none()
}

/// Recommended action operation for the product API server.
const fn recommended_action(
    verdict: &ComparisonVerdict,
    status: &ComparisonStatus,
) -> RecommendedAction {
    match (verdict, status) {
        (_, ComparisonStatus::Inconclusive) => RecommendedAction::ManualReview,
        (_, ComparisonStatus::Degraded | ComparisonStatus::Partial) => {
            RecommendedAction::Investigate
        }
        (ComparisonVerdict::Regressed, _) => RecommendedAction::BlockRelease,
        (ComparisonVerdict::Improved | ComparisonVerdict::Unchanged, _) => {
            RecommendedAction::NoAction
        }
        (ComparisonVerdict::Inconclusive, _) => RecommendedAction::ManualReview,
    }
}

/// Evidence links operation for the product API server.
fn evidence_links(
    current: &StoredRun,
    baseline: Option<&StoredRun>,
) -> Vec<ComparisonEvidenceLink> {
    vec![ComparisonEvidenceLink {
        label: "Evidence Bundle".to_string(),
        current_url: Some(format!("/api/runs/{}/evidence", current.run.id)),
        baseline_url: baseline.map(|stored| format!("/api/runs/{}/evidence", stored.run.id)),
    }]
}

/// Parallelism review operation for the product API server.
pub(crate) fn parallelism_review(flow: &Flow, stored: &StoredRun) -> ParallelismReview {
    let policy = agent_policy(flow, &stored.run);
    let agent_outcomes = child_agent_outcomes(stored, &policy);
    let mut merge_notes = policy.degraded_reason.iter().cloned().collect::<Vec<_>>();
    merge_notes.extend(
        agent_outcomes
            .iter()
            .filter_map(|outcome| outcome.degraded_reason.clone()),
    );
    let has_degraded_child = agent_outcomes.iter().any(|outcome| {
        matches!(outcome.status.as_str(), "timed_out" | "failed" | "missing")
            || outcome.degraded_reason.is_some()
    });
    let parallelism_status =
        if has_degraded_child || policy.parallelism_status == ParallelismStatus::Degraded {
            ParallelismStatus::Degraded
        } else {
            policy.parallelism_status
        };

    ParallelismReview {
        agent_policy: policy,
        agent_outcomes,
        merge_notes,
        parallelism_status,
    }
}

/// Parent review result operation for the product API server.
pub(crate) fn parent_review_result(
    stored: &StoredRun,
    comparison: &RunComparison,
    parallelism: &ParallelismReview,
) -> ParentReviewResult {
    let child_blocked = parallelism
        .agent_outcomes
        .iter()
        .any(|outcome| outcome.verdict.as_deref() == Some("blocked"));
    let child_degraded = parallelism.parallelism_status == ParallelismStatus::Degraded;
    let verdict = if child_blocked || comparison.verdict == ComparisonVerdict::Regressed {
        ParentVerdict::Blocked
    } else if child_degraded || comparison.comparison_status != ComparisonStatus::Complete {
        ParentVerdict::Degraded
    } else if stored.run.status == RunStatus::Done {
        ParentVerdict::Pass
    } else {
        ParentVerdict::NeedsHumanReview
    };
    let recommended_action = match verdict {
        ParentVerdict::Blocked => RecommendedAction::BlockRelease,
        ParentVerdict::Degraded | ParentVerdict::NeedsHumanReview => RecommendedAction::Investigate,
        ParentVerdict::Pass => comparison.recommended_action.clone(),
    };

    ParentReviewResult {
        verdict,
        recommended_action,
        summary: parent_review_summary(stored, parallelism),
        agent_outcomes: parallelism.agent_outcomes.clone(),
        merge_notes: parallelism.merge_notes.clone(),
    }
}

/// Child agent outcomes operation for the product API server.
fn child_agent_outcomes(stored: &StoredRun, policy: &AgentPolicy) -> Vec<AgentOutcome> {
    let reported = stored
        .child_results
        .as_ref()
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(agent_outcome_from_value)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if !reported.is_empty() {
        return reported;
    }
    policy
        .roles
        .iter()
        .map(|role| AgentOutcome {
            agent_run_id: role.agent_run_id.clone(),
            role: role.role.clone(),
            status: "missing".to_string(),
            verdict: None,
            summary: None,
            evidence_refs: Vec::new(),
            degraded_reason: Some("child_agent_result_missing".to_string()),
        })
        .collect()
}

/// Agent outcome from value operation for the product API server.
fn agent_outcome_from_value(value: &Value) -> Option<AgentOutcome> {
    let agent_run_id = value.get("agent_run_id")?.as_str()?.to_string();
    let role = value.get("role")?.as_str()?.to_string();
    Some(AgentOutcome {
        agent_run_id,
        role,
        status: value
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string(),
        verdict: value
            .get("verdict")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        summary: value
            .get("summary")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        evidence_refs: value
            .get("evidence_refs")
            .and_then(Value::as_array)
            .map(|refs| {
                refs.iter()
                    .filter_map(Value::as_str)
                    .map(ToString::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        degraded_reason: value
            .get("degraded_reason")
            .and_then(Value::as_str)
            .map(ToString::to_string),
    })
}

/// Parent review summary operation for the product API server.
fn parent_review_summary(stored: &StoredRun, parallelism: &ParallelismReview) -> String {
    let summary = stored
        .run
        .agent_summary
        .as_deref()
        .unwrap_or("Run completed without an agent summary.");
    format!(
        "{} child agents merged. {summary}",
        parallelism.agent_outcomes.len()
    )
}
