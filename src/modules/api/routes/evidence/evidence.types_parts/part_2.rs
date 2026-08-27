#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Durable artifact metadata exposed in Evidence.
pub struct ArtifactReference {
    /// Product artifact identifier.
    pub(crate) artifact_id: String,
    /// Artifact kind.
    pub(crate) kind: String,
    /// Human-readable artifact label.
    pub(crate) label: String,
    /// Requirement level for reviewability.
    pub(crate) requirement: ArtifactRequirementLevel,
    /// Product purpose.
    pub(crate) purpose: ArtifactPurpose,
    /// Upload/access status.
    pub(crate) status: EvidenceArtifactStatus,
    /// Stable object key, when bytes exist in durable storage.
    pub(crate) object_key: Option<String>,
    /// Content type, when known.
    pub(crate) content_type: Option<String>,
    /// Product-owned artifact URL.
    pub(crate) url: Option<String>,
    /// Retention state.
    pub(crate) retention_status: ArtifactRetentionStatus,
    /// Missing or removed reason.
    pub(crate) reason: Option<String>,
    /// Report fields or findings that cite this artifact.
    pub(crate) cited_by: Vec<String>,
}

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
