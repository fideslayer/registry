use super::{EvidenceRequirementRow, EvidenceRequirementStatus, Flow, StoredRun, RunSuite};

#[path = "run_suites.evidence_references.service.rs"]
/// Extracts evidence references from Run Suite answers.
mod evidence_references;

/// Performs the `evidence_matrix` internal operation.
pub(crate) fn evidence_matrix(
    check: &RunSuite,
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
            evidence_references::evidence_refs_for_requirement(answers, requirement)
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

#[cfg(test)]
#[path = "run_suites.requirements.tests.rs"]
mod tests;
