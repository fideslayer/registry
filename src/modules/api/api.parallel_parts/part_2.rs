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
