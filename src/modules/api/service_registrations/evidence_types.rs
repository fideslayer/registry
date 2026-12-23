#[path = "../routes/evidence/evidence_types/bundle.rs"]
/// Defines the complete evidence-bundle response contract.
pub(crate) mod evidence_types_bundle;

#[path = "../routes/evidence/evidence_types/artifact_status.rs"]
/// Defines reviewability states for evidence artifacts.
pub(crate) mod evidence_types_artifact_status;

#[path = "../routes/evidence/evidence_types/artifact_reference.rs"]
/// Defines durable evidence-artifact reference contracts.
pub(crate) mod evidence_types_artifact_reference;

#[path = "../routes/evidence/evidence_types/artifact_summary.rs"]
/// Defines compact evidence-artifact summary contracts.
pub(crate) mod evidence_types_artifact_summary;
