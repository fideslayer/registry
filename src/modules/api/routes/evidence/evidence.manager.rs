use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence manager data used by the product API server.
pub struct EvidenceManager {
    /// Current value for this API data type.
    #[schema(value_type = Object)]
    pub(crate) current: Option<Value>,
    /// Last result value for this API data type.
    #[schema(value_type = Object)]
    pub(crate) last_result: Option<Value>,
}
