use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Run timeline event data exposed to QA leads.
pub struct RunTimelineEvent {
    /// Event type value for this API data type.
    pub(crate) event_type: String,
    /// Label value for this API data type.
    pub(crate) label: String,
    /// Occurred at value for this API data type.
    pub(crate) occurred_at: Option<String>,
    /// Source value for this API data type.
    pub(crate) source: String,
    /// Artifact url value for this API data type.
    pub(crate) artifact_url: Option<String>,
    /// Detail value for this API data type.
    pub(crate) detail: Option<String>,
}
