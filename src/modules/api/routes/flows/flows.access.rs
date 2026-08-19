use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Protected action that Auth Service authorizes for a System-scoped resource.
pub enum SystemAction {
    /// Represents the `ViewSystem` case.
    ViewSystem,
    /// Represents the `EditSystem` case.
    EditSystem,
    /// Represents the `ManageEnvironments` case.
    ManageEnvironments,
    /// Represents the `CreateFlow` case.
    CreateFlow,
    /// Represents the `EditFlow` case.
    EditFlow,
    /// Represents the `ManageReports` case.
    ManageReports,
    /// Represents the `TriggerRun` case.
    TriggerRun,
    /// Represents the `ViewReport` case.
    ViewReport,
    /// Represents the `ManageAccess` case.
    ManageAccess,
    /// Represents the `DeleteSystem` case.
    DeleteSystem,
}
