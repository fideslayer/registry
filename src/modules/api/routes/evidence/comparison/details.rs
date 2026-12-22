use serde::{Deserialize, Serialize};

/// Meaningful comparison change used by release review.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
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

/// Evidence link used by the comparison panel.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ComparisonEvidenceLink {
    /// Link label value for this API data type.
    pub(crate) label: String,
    /// Current run evidence URL.
    pub(crate) current_url: Option<String>,
    /// Baseline run evidence URL.
    pub(crate) baseline_url: Option<String>,
}
