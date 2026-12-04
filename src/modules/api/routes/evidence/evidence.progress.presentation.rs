use super::RunStatus;

/// Returns the final progress-phase label for a run status.
pub(crate) const fn report_label(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Done => "Report ready",
        RunStatus::Blocked => "Blocked",
        RunStatus::Failed => "Failed",
        RunStatus::Stopped => "Stopped",
        _ => "Report pending",
    }
}

/// Returns the final progress-phase detail for a run status and report availability.
pub(crate) const fn report_detail(status: RunStatus, has_report: bool) -> &'static str {
    match status {
        RunStatus::Done => "Report and confidence are ready for human Go/No-Go review.",
        RunStatus::Blocked => "Run found a release blocker that needs review.",
        RunStatus::Failed => "Runtime failed before a complete Report was produced.",
        RunStatus::Stopped => "Run was stopped before completion.",
        _ if has_report => "Partial Report is available while the run finishes.",
        _ => "Waiting for Report and confidence.",
    }
}
