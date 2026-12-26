use super::{RunProgressItem, RunProgressPhase, RunProgressState, RunStatus};

/// Sets each step state from the run status. A run that has ended has no active step.
pub(crate) fn decorate_progress(
    items: Vec<(RunProgressItem, bool)>,
    status: RunStatus,
) -> Vec<RunProgressItem> {
    let first_unfinished = items.iter().position(|(_, done)| !done);
    items
        .into_iter()
        .enumerate()
        .map(|(index, (mut item, done))| {
            let first = first_unfinished == Some(index);
            item.state = match status {
                _ if done => RunProgressState::Complete,
                RunStatus::Failed | RunStatus::Blocked | RunStatus::Stopped
                    if first || item.phase == RunProgressPhase::ReportReady =>
                {
                    RunProgressState::Blocked
                }
                RunStatus::Ready | RunStatus::Initializing | RunStatus::Running if first => {
                    RunProgressState::Active
                }
                _ => RunProgressState::Pending,
            };
            item
        })
        .collect()
}
