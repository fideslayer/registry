use super::outcomes::child_agent_outcomes;
use super::super::{AgentPolicy, Flow, ParallelismReview, ParallelismStatus, StoredRun};
use crate::modules::api::service::agent_policy;

/// Projects policy and child outcomes into a reviewable parallelism result.
pub(crate) fn parallelism_review(flow: &Flow, stored: &StoredRun) -> ParallelismReview {
    let policy = agent_policy(flow, &stored.run);
    let agent_outcomes = child_agent_outcomes(stored, &policy);
    let mut merge_notes = policy.degraded_reason.iter().cloned().collect::<Vec<_>>();
    merge_notes.extend(agent_outcomes.iter().filter_map(|outcome| outcome.degraded_reason.clone()));
    ParallelismReview {
        parallelism_status: effective_parallelism_status(&policy, &agent_outcomes),
        agent_policy: policy,
        agent_outcomes,
        merge_notes,
    }
}

/// Computes the status after policy and child outcome degradation.
fn effective_parallelism_status(
    policy: &AgentPolicy,
    outcomes: &[super::super::AgentOutcome],
) -> ParallelismStatus {
    let degraded_child = outcomes.iter().any(|outcome| {
        matches!(outcome.status.as_str(), "timed_out" | "failed" | "missing")
            || outcome.degraded_reason.is_some()
    });
    if degraded_child || policy.parallelism_status == ParallelismStatus::Degraded {
        ParallelismStatus::Degraded
    } else {
        policy.parallelism_status
    }
}
