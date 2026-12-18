use serde::Deserialize;

use crate::modules::api::service::ReviewDecision;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Review request data used by the product API server.
pub struct ReviewRequest {
    /// Decision value for this API data type.
    pub(crate) decision: ReviewDecision,
    /// Note value for this API data type.
    pub(crate) note: Option<String>,
}
