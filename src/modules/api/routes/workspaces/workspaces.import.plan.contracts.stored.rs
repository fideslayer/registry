/// Persisted import document and state fingerprint for a pending plan.
pub(crate) struct StoredWorkspaceImportPlan {
    /// Holds the `document` value.
    pub(crate) document: super::super::super::export::WorkspaceImport,
    /// Holds the `fingerprint` value.
    pub(crate) fingerprint: String,
    /// Holds the `status` value.
    pub(crate) status: String,
}
