use super::super::{empty_to_none, now_iso, Run, UpdateRunRequest};

/// Applies an editable human review update to a Run projection.
pub(crate) fn apply_review_update(run: &mut Run, request: UpdateRunRequest) {
    if let Some(decision) = request.review_decision {
        run.review_decision = Some(decision);
        run.reviewed_at = Some(now_iso());
    }
    if let Some(note) = request.review_note {
        run.review_note = empty_to_none(Some(note));
    }
}
