use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::run_types::Run;

/// Stored run data used by the product API server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredRun {
    #[serde(flatten)]
    /// Run value for this API data type.
    pub(crate) run: Run,
    /// Manager current value for this API data type.
    pub(crate) manager_current: Option<Value>,
    /// Manager last result value for this API data type.
    pub(crate) manager_last_result: Option<Value>,
    /// Manager langsmith value for this API data type.
    pub(crate) manager_langsmith: Option<Value>,
    #[serde(default)]
    /// Adapter-owned trace identifier for the run.
    pub(crate) trace_id: Option<String>,
    #[serde(default)]
    /// W3C traceparent propagated from the adapter into the harness.
    pub(crate) traceparent: Option<String>,
    #[serde(default)]
    /// Harness job identifier correlated by the adapter.
    pub(crate) harness_job_id: Option<String>,
    #[serde(default)]
    /// Merged child-agent results reported by the runtime harness.
    pub(crate) child_results: Option<Value>,
}
