use serde_json::Value;

use super::{
    AgentOutcome, AgentPolicy, ComparisonStatus, ComparisonVerdict, Flow, ParallelismReview,
    ParallelismStatus, ParentReviewResult, ParentVerdict, RecommendedAction, RunComparison,
    RunStatus, StoredRun,
};

use crate::modules::api::service::agent_policy;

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
