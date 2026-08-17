use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Protected action that Auth Service authorizes for a System-scoped resource.
pub enum SystemAction {
    ViewSystem,
    EditSystem,
    ManageEnvironments,
    CreateFlow,
    EditFlow,
    ManageReports,
    TriggerRun,
    ViewReport,
    ManageAccess,
    DeleteSystem,
}
