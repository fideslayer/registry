use serde::Deserialize;

use crate::modules::api::service::ReviewDecision;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Editable human-review fields for a persisted Run.
pub struct UpdateRunRequest {
    /// Optional review decision to record.
    pub(crate) review_decision: Option<ReviewDecision>,
    /// Optional human-review note to record or clear.
    pub(crate) review_note: Option<String>,
}
