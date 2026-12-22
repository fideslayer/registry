use super::{RunProgressItem, RunProgressState};

/// Converts completion booleans into complete, active, pending, or blocked states.
pub(crate) fn decorate_progress(
    items: Vec<(RunProgressItem, bool)>,
    blocked: bool,
) -> Vec<RunProgressItem> {
    let active_index = items
        .iter()
        .position(|(_, done)| !done)
        .unwrap_or_else(|| items.len().saturating_sub(1));
    items
        .into_iter()
        .enumerate()
        .map(|(index, (mut item, done))| {
            item.state = if blocked && index == active_index {
                RunProgressState::Blocked
            } else if done {
                RunProgressState::Complete
            } else if index == active_index {
                RunProgressState::Active
            } else {
                RunProgressState::Pending
            };
            item
        })
        .collect()
}
