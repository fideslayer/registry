use serde::{Deserialize, Serialize};

use super::evidence_types_artifact_status::EvidenceArtifactStatus;
use crate::modules::api::service::evidence_artifact_contracts::ArtifactRequirementLevel;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence artifact summary data used by the product API server.
pub struct EvidenceArtifactSummary {
    /// Kind value for this API data type.
    pub(crate) kind: String,
    /// Label value for this API data type.
    pub(crate) label: String,
    /// Status value for this API data type.
    pub(crate) status: EvidenceArtifactStatus,
    /// Requirement level for reviewability.
    pub(crate) requirement: ArtifactRequirementLevel,
    /// Url value for this API data type.
    pub(crate) url: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}
