use crate::modules::api::service::{
    ApiError, EvidenceKind, EvidenceRequirement, RunStepResult, StepStatus,
};

/// True when the step satisfies `text`: a non-empty note or a declared `text` kind.
fn has_text(step: &RunStepResult) -> bool {
    step.note.as_deref().is_some_and(|note| !note.trim().is_empty())
        || step.evidence_kinds.contains(&EvidenceKind::Text)
}

/// True when the step carries any evidence: a reference or text.
fn has_any_evidence(step: &RunStepResult) -> bool {
    !step.evidence.is_empty() || has_text(step)
}

/// True when the step attaches the kind. A non-empty note satisfies `text`.
fn attaches(step: &RunStepResult, kind: EvidenceKind) -> bool {
    match kind {
        EvidenceKind::Text => has_text(step),
        _ => step.evidence_kinds.contains(&kind) && !step.evidence.is_empty(),
    }
}

/// True when a passed step attaches the kind the requirement names.
pub(crate) fn satisfies(steps: &[RunStepResult], need: &EvidenceRequirement) -> bool {
    steps
        .iter()
        .any(|step| step.key == need.step_key && step.status == StepStatus::Passed && attaches(step, need.kind))
}

/// Rejects a passed step that lacks evidence its Flow requires.
/// shortcut: a skipped or missing step is not checked, plan coverage owns that; revisit with #261.
pub(crate) fn check_requirements(
    steps: &[RunStepResult],
    required: &[EvidenceRequirement],
) -> Result<(), ApiError> {
    for need in required {
        let missing = steps.iter().any(|step| {
            step.key == need.step_key && step.status == StepStatus::Passed && !attaches(step, need.kind)
        });
        if missing {
            return Err(ApiError::BadRequest(format!(
                "step `{}` needs {:?} evidence to pass",
                need.step_key, need.kind
            )));
        }
    }
    Ok(())
}

/// Grades evidence: `strong` when every passed step declares a non-text kind and attaches at least one
/// evidence reference, `none` when a step passed and no step has any evidence (no reference and no
/// text, so no Flow requirement could be met), `weaker` when there is only text or a declared kind
/// lacks a reference, else `standard`.
pub(crate) fn strength(steps: &[RunStepResult]) -> &'static str {
    let visual = |step: &RunStepResult| {
        !step.evidence.is_empty()
            && step.evidence_kinds.iter().any(|kind| *kind != EvidenceKind::Text)
    };
    let mut passed = steps.iter().filter(|step| step.status == StepStatus::Passed).peekable();
    let strong = passed.peek().is_some() && passed.all(visual);
    let has_refs = steps.iter().any(|step| !step.evidence.is_empty());
    let declared = steps.iter().any(|step| !step.evidence_kinds.is_empty());
    let any_passed = steps.iter().any(|step| step.status == StepStatus::Passed);
    let any_evidence = steps.iter().any(has_any_evidence);
    if strong {
        "strong"
    } else if any_passed && !any_evidence {
        "none"
    } else if !has_refs || (declared && !steps.iter().any(visual)) {
        "weaker"
    } else {
        "standard"
    }
}

#[cfg(test)]
#[path = "runs.evidence_check_tests.rs"]
mod tests;
