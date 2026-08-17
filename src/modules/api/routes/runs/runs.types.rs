use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::EnvironmentRef;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Run data used by the product API server.
pub struct Run {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Flow id value for this API data type.
    pub(crate) flow_id: String,
    /// Status value for this API data type.
    pub(crate) status: RunStatus,
    /// Confidence value for this API data type.
    pub(crate) confidence: Option<f64>,
    /// Agent result score from 0.0 to 1.0.
    #[serde(default, deserialize_with = "deserialize_agent_result")]
    pub(crate) agent_result: Option<f64>,
    /// Agent summary value for this API data type.
    pub(crate) agent_summary: Option<String>,
    /// Report value for this API data type.
    pub(crate) report: Option<String>,
    #[serde(default)]
    /// Structured report answers returned by the runtime agent.
    #[schema(value_type = Object)]
    pub(crate) report_answers: Option<Value>,
    /// Blocked bucket value for this API data type.
    pub(crate) blocked_bucket: Option<String>,
    /// Review decision value for this API data type.
    pub(crate) review_decision: Option<ReviewDecision>,
    /// Review note value for this API data type.
    pub(crate) review_note: Option<String>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
    /// Finished at value for this API data type.
    pub(crate) finished_at: Option<String>,
    /// Reviewed at value for this API data type.
    pub(crate) reviewed_at: Option<String>,
    /// Archived at value for this API data type.
    pub(crate) archived_at: Option<String>,
    #[serde(default)]
    /// Soft-deletion timestamp; deleted Runs are not returned by product APIs.
    pub(crate) deleted_at: Option<String>,
    #[serde(default)]
    /// Source that created the run.
    pub(crate) trigger: RunTrigger,
    #[serde(default)]
    /// Owning schedule id when this was a scheduled run.
    pub(crate) schedule_id: Option<String>,
    #[serde(default)]
    /// Scheduled occurrence timestamp when this was a scheduled run.
    pub(crate) scheduled_for: Option<String>,
    #[serde(default)]
    /// Deployment environment selected for the application under test (for
    /// example, development, staging, or production), not an execution layer.
    pub(crate) environment_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Canonical System-scoped deployment Environment selected for this Run.
    /// This is the authoritative typed identity; `environment_key` remains a
    /// compatibility projection for existing clients and stored Run rows.
    pub(crate) environment: Option<EnvironmentRef>,
    #[serde(default)]
    /// Explicit agent execution layer selected when a Ready Run is executed.
    pub(crate) execution_target: Option<RunExecutionTarget>,
}

#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Run trigger sources used by the product API server.
pub enum RunTrigger {
    /// User-started run.
    #[default]
    Manual,
    /// Scheduler-started run.
    Scheduled,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Run status states used by the product API server.
pub enum RunStatus {
    /// Created and waiting for an explicit execution choice.
    Ready,
    /// Initializing state for this API enum.
    Initializing,
    /// Running state for this API enum.
    Running,
    /// Done state for this API enum.
    Done,
    /// Blocked state for this API enum.
    Blocked,
    /// Stopped state for this API enum.
    Stopped,
    /// Failed state for this API enum.
    Failed,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Agent execution layers for a Run. These are independent of the deployment
/// environment that identifies the application target under test.
pub enum RunExecutionTarget {
    /// Start through the user's locally configured agent runtime.
    LocalAgent,
    /// Reserved for managed remote execution; currently disabled.
    Remote,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Review decision states used by the product API server.
pub enum ReviewDecision {
    /// Pass state for this API enum.
    Pass,
    /// Block state for this API enum.
    Block,
    /// Exception state for this API enum.
    Exception,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Stored run data used by the product API server.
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

/// Deserialize agent result operation for the product API server.
fn deserialize_agent_result<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.and_then(|value| match value {
        Value::Number(number) => number
            .as_f64()
            .filter(|score| (0.0..=1.0).contains(score) && score.is_finite()),
        Value::String(status) if status == "pass" => Some(1.0),
        Value::String(status) if status == "failed" => Some(0.0),
        _ => None,
    }))
}
