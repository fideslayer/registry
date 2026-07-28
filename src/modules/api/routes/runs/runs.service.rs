use serde::Deserialize;

use super::ReviewDecision;

#[derive(Debug, Deserialize)]
/// Review request data used by the product API server.
pub struct ReviewRequest {
    /// Decision value for this API data type.
    pub(crate) decision: ReviewDecision,
    /// Note value for this API data type.
    pub(crate) note: Option<String>,
}

#[derive(Debug, Deserialize)]
/// Stop request data used by the product API server.
pub struct StopRequest {}
