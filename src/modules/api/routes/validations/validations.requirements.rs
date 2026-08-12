use serde_json::Value;

use super::{EvidenceRequirementRow, EvidenceRequirementStatus, Flow, StoredRun, Validation};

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

fn evidence_requirements(flow: &Flow) -> Vec<String> {
    flow.report_template
        .as_ref()
        .and_then(|template| template.get("evidence_requirements"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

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
