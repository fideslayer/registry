use serde_json::Value;

use super::{EvidenceRequirementRow, EvidenceRequirementStatus, Flow, StoredRun, Validation};

/// Performs the `evidence_matrix` internal operation.
pub(crate) fn evidence_matrix(
    check: &Validation,
    attached: &[&StoredRun],
    flows: &[Flow],
) -> Vec<EvidenceRequirementRow> {
    check
        .flow_ids
        .iter()
        .filter_map(|flow_id| {
            flows
                .iter()
                .find(|flow| flow.id == *flow_id)
                .map(|flow| (flow_id, flow))
        })
        .flat_map(|(flow_id, flow)| {
            evidence_requirements(flow)
                .into_iter()
                .map(move |requirement| row(flow_id, &requirement, attached))
        })
        .collect()
}

/// Performs the `row` internal operation.
fn row(flow_id: &str, requirement: &str, attached: &[&StoredRun]) -> EvidenceRequirementRow {
    let run = attached
        .iter()
        .find(|stored| stored.run.flow_id == flow_id)
        .copied();
    let evidence_refs = run
        .and_then(|stored| stored.run.report_answers.as_ref())
        .map_or_else(Vec::new, |answers| {
            evidence_refs_for_requirement(answers, requirement)
        });
    let status = if evidence_refs.is_empty() {
        EvidenceRequirementStatus::Missing
    } else {
        EvidenceRequirementStatus::Satisfied
    };
    EvidenceRequirementRow {
        flow_id: flow_id.to_string(),
        run_id: run.map(|stored| stored.run.id.clone()),
        requirement: requirement.to_string(),
        status,
        evidence_refs,
    }
}

/// Performs the `evidence_requirements` internal operation.
const fn evidence_requirements(_flow: &Flow) -> Vec<String> {
    Vec::new()
}

/// Performs the `evidence_refs_for_requirement` internal operation.
fn evidence_refs_for_requirement(value: &Value, requirement: &str) -> Vec<String> {
    let token = requirement
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    if token.is_empty() || !value.to_string().to_lowercase().contains(&token) {
        return Vec::new();
    }
    evidence_refs(value)
}

/// Performs the `evidence_refs` internal operation.
fn evidence_refs(value: &Value) -> Vec<String> {
    match value {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, val)| {
                if key == "evidence_refs" || key == "evidence" {
                    string_array(val)
                } else {
                    evidence_refs(val)
                }
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(evidence_refs).collect(),
        _ => Vec::new(),
    }
}

/// Performs the `string_array` internal operation.
fn string_array(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
#[path = "validations.requirements_tests.rs"]
mod tests;
