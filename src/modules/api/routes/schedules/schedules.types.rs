use serde::{Deserialize, Serialize};

use super::RunStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Weekday-daily schedule definition for one flow and environment.
pub struct Schedule {
    /// Id value for this schedule.
    pub(crate) id: String,
    /// Owning System id. Scheduling is configured at the System boundary.
    #[serde(default)]
    pub(crate) system_id: String,
    /// Flow id targeted by this schedule.
    pub(crate) flow_id: String,
    /// Flow version snapshot to use for comparison identity.
    pub(crate) flow_version: Option<String>,
    /// Environment identity targeted by this schedule.
    pub(crate) environment_key: String,
    /// Whether the schedule is enabled.
    pub(crate) enabled: bool,
    /// Cadence name. v0.1.3 only supports `weekday_daily`.
    pub(crate) cadence: ScheduleCadence,
    /// Local HH:MM time for the weekday trigger.
    pub(crate) local_time: String,
    /// IANA timezone name supplied by the user or browser.
    pub(crate) timezone: String,
    /// Next scheduled occurrence in UTC.
    pub(crate) next_run_at: String,
    /// Last scheduled run id, when a run was enqueued.
    pub(crate) last_scheduled_run_id: Option<String>,
    /// Last scheduled run status or skipped state.
    pub(crate) last_scheduled_run_status: Option<ScheduleRunStatus>,
    /// Pause reason, when disabled intentionally.
    pub(crate) paused_reason: Option<String>,
    /// Last occurrence status shown in the client.
    pub(crate) last_occurrence: Option<ScheduledOccurrence>,
    /// Created at value for this schedule.
    pub(crate) created_at: String,
    /// Updated at value for this schedule.
    pub(crate) updated_at: String,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Supported schedule cadences.
pub enum ScheduleCadence {
    /// One run every business day.
    WeekdayDaily,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Create schedule request payload.
pub struct CreateScheduleRequest {
    /// Flow id targeted by this schedule.
    pub(crate) flow_id: String,
    /// Environment identity targeted by this schedule.
    pub(crate) environment_key: String,
    /// Local HH:MM time for the weekday trigger.
    pub(crate) local_time: String,
    /// IANA timezone name supplied by the user or browser.
    pub(crate) timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Replace schedule request payload.
pub struct UpdateScheduleRequest {
    /// Flow id targeted by this schedule.
    pub(crate) flow_id: String,
    /// Environment identity targeted by this schedule.
    pub(crate) environment_key: String,
    /// Local HH:MM time for the weekday trigger.
    pub(crate) local_time: String,
    /// IANA timezone name supplied by the user or browser.
    pub(crate) timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Pause schedule request payload.
pub struct PauseScheduleRequest {
    /// Pause reason for the schedule.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Last due scheduled occurrence.
pub struct ScheduledOccurrence {
    /// Schedule id for this occurrence.
    pub(crate) schedule_id: String,
    /// Scheduled timestamp.
    pub(crate) scheduled_for: String,
    /// Status of the occurrence.
    pub(crate) status: ScheduleRunStatus,
    /// Active run id when skipped for overlap.
    pub(crate) active_run_id: Option<String>,
    /// Attempt count used by the scheduler.
    pub(crate) attempt_count: u8,
    /// Next run at after processing this occurrence.
    pub(crate) next_run_at: String,
    /// Processed at value.
    pub(crate) processed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Status shown for a scheduled occurrence.
pub enum ScheduleRunStatus {
    /// Run was enqueued.
    Enqueued,
    /// Run was skipped because another scheduled run was active.
    SkippedOverlap,
    /// Scheduler/runtime failed before a trustworthy result existed.
    FailedTransient,
    /// Current status of the associated run.
    Run(RunStatus),
}
