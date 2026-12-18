use serde::Deserialize;

use crate::modules::api::service::{AgentSummarySpan, RunStepResult, RunUsage};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request body for submitting the one-time local-agent result of a Run.
pub struct SubmitRunResultRequest {
    /// Step results produced by the local agent.
    pub(crate) steps: Vec<RunStepResult>,
    /// Optional human-readable report text.
    pub(crate) report: Option<String>,
    /// Optional agent summary split into phrases that cite evidence. Plain `report` text stays valid.
    pub(crate) agent_summary_spans: Option<Vec<AgentSummarySpan>>,
    /// Optional structured report answers.
    #[schema(value_type = Object)]
    pub(crate) report_answers: Option<serde_json::Value>,
    /// Optional confidence score reported by the local agent.
    pub(crate) confidence: Option<f64>,
    /// Optional usage the local agent self-reports for this Run.
    pub(crate) usage: Option<RunUsage>,
}
