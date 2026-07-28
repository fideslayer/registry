use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Flow data used by the product API server.
pub struct Flow {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Name value for this API data type.
    pub(crate) name: String,
    /// Target url value for this API data type.
    pub(crate) target_url: String,
    /// Goal value for this API data type.
    pub(crate) goal: String,
    /// Auth hint value for this API data type.
    pub(crate) auth_hint: Option<String>,
    /// Success hint value for this API data type.
    pub(crate) success_hint: Option<String>,
    #[serde(default)]
    /// Report template JSON that tells the agent which answers to return.
    pub(crate) report_template: Option<Value>,
    #[serde(default)]
    /// Requested number of child agents for the flow.
    pub(crate) agent_count: Option<u8>,
    #[serde(default)]
    /// Optional advanced child-agent roles.
    pub(crate) agent_roles: Option<Vec<String>>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

#[derive(Debug, Deserialize)]
/// Create flow request data used by the product API server.
pub struct CreateFlowRequest {
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Target url value for this API data type.
    pub(crate) target_url: String,
    /// Goal value for this API data type.
    pub(crate) goal: String,
    /// Auth hint value for this API data type.
    pub(crate) auth_hint: Option<String>,
    /// Success hint value for this API data type.
    pub(crate) success_hint: Option<String>,
    /// Report template JSON that tells the agent which answers to return.
    pub(crate) report_template: Option<Value>,
    /// Requested number of child agents for the flow.
    pub(crate) agent_count: Option<u8>,
    /// Optional advanced child-agent roles.
    pub(crate) agent_roles: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Run status states used by the product API server.
pub enum RunStatus {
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

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Review decision states used by the product API server.
pub enum ReviewDecision {
    /// Pass state for this API enum.
    Pass,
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

#[derive(Debug, Serialize, Deserialize)]
/// Evidence data used by the product API server.
pub struct Evidence {
    /// Run value for this API data type.
    pub(crate) run: Run,
    /// Logs value for this API data type.
    pub(crate) logs: Vec<String>,
    /// Artifacts value for this API data type.
    pub(crate) artifacts: Vec<Value>,
    /// Artifact summary value for this API data type.
    pub(crate) artifact_summary: Vec<EvidenceArtifactSummary>,
    /// Review-oriented timeline derived from useful trace and fallback events.
    pub(crate) run_timeline: Vec<RunTimelineEvent>,
    /// Trace availability and correlation status for this run.
    pub(crate) trace: TraceReviewStatus,
    /// Canonical current-vs-baseline comparison for this run.
    pub(crate) comparison: RunComparison,
    /// Parallel child-agent merge status for the parent run.
    pub(crate) parallelism: ParallelismReview,
    /// Compact parent review result merged from comparison and child agents.
    pub(crate) parent_review: ParentReviewResult,
    /// Langsmith value for this API data type.
    pub(crate) langsmith: Option<Value>,
    /// Manager value for this API data type.
    pub(crate) manager: EvidenceManager,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Evidence artifact status data used by the product API server.
pub enum EvidenceArtifactStatus {
    /// Required evidence artifact is present.
    Ready,
    /// Required evidence artifact is not present.
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Evidence artifact summary data used by the product API server.
pub struct EvidenceArtifactSummary {
    /// Kind value for this API data type.
    pub(crate) kind: String,
    /// Label value for this API data type.
    pub(crate) label: String,
    /// Status value for this API data type.
    pub(crate) status: EvidenceArtifactStatus,
    /// Url value for this API data type.
    pub(crate) url: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
/// Evidence manager data used by the product API server.
pub struct EvidenceManager {
    /// Current value for this API data type.
    pub(crate) current: Option<Value>,
    /// Last result value for this API data type.
    pub(crate) last_result: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Bounded parallel child-agent policy for a flow run.
pub struct AgentPolicy {
    /// User-requested child-agent count before clamping.
    pub(crate) requested_agent_count: u8,
    /// Effective child-agent count after product bounds are applied.
    pub(crate) effective_agent_count: u8,
    /// Child-agent roles sent to the runtime.
    pub(crate) roles: Vec<AgentRoleAssignment>,
    /// Parallelism status for this run.
    pub(crate) parallelism_status: ParallelismStatus,
    /// Degradation reason when requested parallelism is constrained.
    pub(crate) degraded_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Role assignment for one child agent under a parent run.
pub struct AgentRoleAssignment {
    /// Stable child-agent run identifier.
    pub(crate) agent_run_id: String,
    /// Role name for this child agent.
    pub(crate) role: String,
    /// Natural-language mission for this child agent.
    pub(crate) mission: String,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Parallel child-agent completeness states.
pub enum ParallelismStatus {
    /// Requested parallelism was fully planned and observed.
    Complete,
    /// Parallelism ran with partial or constrained evidence.
    Degraded,
    /// Only one agent is configured for this flow.
    SingleAgent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Review status for child agents under one parent run.
pub struct ParallelismReview {
    /// Child-agent policy used for this run.
    pub(crate) agent_policy: AgentPolicy,
    /// Observed child-agent outcomes from runtime output.
    pub(crate) agent_outcomes: Vec<AgentOutcome>,
    /// Merge notes that explain degraded or contradictory child evidence.
    pub(crate) merge_notes: Vec<String>,
    /// Overall parallel evidence status for the parent run.
    pub(crate) parallelism_status: ParallelismStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// One child-agent outcome included in the merged parent result.
pub struct AgentOutcome {
    /// Child-agent run identifier.
    pub(crate) agent_run_id: String,
    /// Child-agent role.
    pub(crate) role: String,
    /// Child-agent execution status.
    pub(crate) status: String,
    /// Child-agent product verdict, when reported.
    pub(crate) verdict: Option<String>,
    /// Child-agent summary, when reported.
    pub(crate) summary: Option<String>,
    /// Evidence references produced by this child agent.
    pub(crate) evidence_refs: Vec<String>,
    /// Reason this child outcome is degraded, timed out, or missing.
    pub(crate) degraded_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Compact review result synthesized for the parent run.
pub struct ParentReviewResult {
    /// Parent-level verdict after union-plus-severity merge.
    pub(crate) verdict: ParentVerdict,
    /// Recommended reviewer action.
    pub(crate) recommended_action: RecommendedAction,
    /// One-sentence merged review summary.
    pub(crate) summary: String,
    /// Child-agent outcome summaries included in the merge.
    pub(crate) agent_outcomes: Vec<AgentOutcome>,
    /// Merge notes and uncertainty/degradation explanations.
    pub(crate) merge_notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Parent review verdict after merging child-agent evidence.
pub enum ParentVerdict {
    /// All credible child evidence supports passing the flow.
    Pass,
    /// One or more credible child agents found a product blocker.
    Blocked,
    /// Child evidence is incomplete or runtime-constrained.
    Degraded,
    /// Child evidence contradicts and needs a human reviewer.
    NeedsHumanReview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Local trace capture status states used by the product API server.
pub enum TraceStatus {
    /// Available state for this API enum.
    Available,
    /// Partial state for this API enum.
    Partial,
    /// Unavailable state for this API enum.
    Unavailable,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Remote trace export status states used by the product API server.
pub enum RemoteTraceExportStatus {
    /// Available state for this API enum.
    Available,
    /// Unavailable state for this API enum.
    Unavailable,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Trace correlation status states used by the product API server.
pub enum TraceCorrelationStatus {
    /// Available state for this API enum.
    Available,
    /// Degraded state for this API enum.
    Degraded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Trace review status shown alongside the Evidence Bundle.
pub struct TraceReviewStatus {
    /// Local trace capture status value for this API data type.
    pub(crate) trace_status: TraceStatus,
    /// Local trace capture reason value for this API data type.
    pub(crate) trace_status_reason: Option<String>,
    /// Remote trace export status value for this API data type.
    pub(crate) remote_trace_export_status: RemoteTraceExportStatus,
    /// Remote trace export reason value for this API data type.
    pub(crate) remote_trace_export_status_reason: Option<String>,
    /// Trace correlation status value for this API data type.
    pub(crate) trace_correlation_status: TraceCorrelationStatus,
    /// Trace correlation reason value for this API data type.
    pub(crate) trace_correlation_status_reason: Option<String>,
    /// Trace id value for this API data type.
    pub(crate) trace_id: Option<String>,
    /// Traceparent value for this API data type.
    pub(crate) traceparent: Option<String>,
    /// Harness job id value for this API data type.
    pub(crate) harness_job_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Canonical comparison result for a current run and selected baseline.
pub struct RunComparison {
    /// Comparison verdict for release review.
    pub(crate) verdict: ComparisonVerdict,
    /// Current run id value for this API data type.
    pub(crate) current_run_id: String,
    /// Selected baseline run id, when available.
    pub(crate) baseline_run_id: Option<String>,
    /// Comparison key used for baseline selection.
    pub(crate) comparison_key: ComparisonKey,
    /// Baseline selection metadata.
    pub(crate) baseline_selection: BaselineSelection,
    /// Baseline run summary, when available.
    pub(crate) baseline_run: Option<ComparisonRunSummary>,
    /// Current run summary.
    pub(crate) current_run: ComparisonRunSummary,
    /// Meaningful changes that may affect release confidence.
    pub(crate) meaningful_changes: Vec<MeaningfulChange>,
    /// Evidence links for current and baseline run outputs.
    pub(crate) evidence_links: Vec<ComparisonEvidenceLink>,
    /// Recommended reviewer action.
    pub(crate) recommended_action: RecommendedAction,
    /// Completeness status for this comparison.
    pub(crate) comparison_status: ComparisonStatus,
    /// Reason for partial, degraded, or inconclusive status.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Comparison verdict states used by the product API server.
pub enum ComparisonVerdict {
    /// Current run improved over baseline.
    Improved,
    /// Current run regressed against baseline.
    Regressed,
    /// Current run is meaningfully unchanged.
    Unchanged,
    /// Comparison cannot produce a confident verdict.
    Inconclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Comparison completeness states used by the product API server.
pub enum ComparisonStatus {
    /// Comparison has enough evidence and compatible inputs.
    Complete,
    /// Comparison is valid but some inputs changed.
    Partial,
    /// Comparison is valid but evidence is missing.
    Degraded,
    /// Comparison cannot be made confidently.
    Inconclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Reviewer action recommended by the canonical comparison.
pub enum RecommendedAction {
    /// No reviewer action is needed.
    NoAction,
    /// Reviewer should investigate changed evidence.
    Investigate,
    /// Reviewer should rerun before deciding.
    Rerun,
    /// Reviewer should block release.
    BlockRelease,
    /// Reviewer should manually review comparison context.
    ManualReview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Stable identity fields used to select compatible baselines.
pub struct ComparisonKey {
    /// Flow id value for this API data type.
    pub(crate) flow_id: String,
    /// Flow version value for this API data type.
    pub(crate) flow_version: String,
    /// Environment key value for this API data type.
    pub(crate) environment_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Baseline selection metadata used by comparison surfaces.
pub struct BaselineSelection {
    /// Selection strategy value for this API data type.
    pub(crate) strategy: String,
    /// Selected completed timestamp, when a baseline exists.
    pub(crate) selected_completed_at: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Compact run summary used by comparison surfaces.
pub struct ComparisonRunSummary {
    /// Run id value for this API data type.
    pub(crate) run_id: String,
    /// Status value for this API data type.
    pub(crate) status: RunStatus,
    /// Verdict score value for this API data type.
    pub(crate) agent_result: Option<f64>,
    /// Target or environment label for this run.
    pub(crate) environment_key: String,
    /// Completed at value for this API data type.
    pub(crate) completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Meaningful comparison change used by release review.
pub struct MeaningfulChange {
    /// Change type value for this API data type.
    pub(crate) change_type: String,
    /// Human-readable label for this change.
    pub(crate) label: String,
    /// Baseline value summary.
    pub(crate) baseline: Option<String>,
    /// Current value summary.
    pub(crate) current: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Evidence link used by the comparison panel.
pub struct ComparisonEvidenceLink {
    /// Link label value for this API data type.
    pub(crate) label: String,
    /// Current run evidence URL.
    pub(crate) current_url: Option<String>,
    /// Baseline run evidence URL.
    pub(crate) baseline_url: Option<String>,
}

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
