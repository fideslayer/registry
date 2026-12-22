use super::{RunProgressItem, RunProgressPhase, RunProgressState};

/// Builds one progress item with its completion flag.
pub(crate) fn progress_item(
    phase: RunProgressPhase,
    label: &str,
    detail: &str,
    done: bool,
    proof: Option<String>,
) -> (RunProgressItem, bool) {
    (
        RunProgressItem {
            phase,
            label: label.to_string(),
            detail: detail.to_string(),
            state: RunProgressState::Pending,
            proof,
        },
        done,
    )
}
