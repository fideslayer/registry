use super::super::{empty_to_none, Run, UpdateRunRequest};

/// Applies an editable human review update to a Run projection.
pub(crate) fn apply_review_update(run: &mut Run, request: UpdateRunRequest) {
    if let Some(decision) = request.review_decision {
        run.record_review(decision);
    }
    if let Some(note) = request.review_note {
        run.review_note = empty_to_none(Some(note));
    }
}
