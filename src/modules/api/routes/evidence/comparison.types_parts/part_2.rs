#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Compact run summary used by comparison surfaces.
pub struct ComparisonRunSummary {
    /// Run id value for this API data type.
    pub(crate) run_id: String,
    /// Status value for this API data type.
    pub(crate) status: RunStatus,
    /// Verdict score value for this API data type.
    pub(crate) agent_result: Option<f64>,
    /// Target System-scoped Environment for this run.
    pub(crate) environment: EnvironmentRef,
    /// Completed at value for this API data type.
    pub(crate) completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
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

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence link used by the comparison panel.
pub struct ComparisonEvidenceLink {
    /// Link label value for this API data type.
    pub(crate) label: String,
    /// Current run evidence URL.
    pub(crate) current_url: Option<String>,
    /// Baseline run evidence URL.
    pub(crate) baseline_url: Option<String>,
}
