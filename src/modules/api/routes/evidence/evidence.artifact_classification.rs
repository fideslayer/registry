use super::{ArtifactPurpose, ArtifactRequirementLevel};

/// Classifies a runtime artifact's required evidence level.
pub(crate) fn requirement_for(kind: &str) -> ArtifactRequirementLevel {
    match kind {
        "playwright-trace" => ArtifactRequirementLevel::Required,
        "log" | "screenshot" => ArtifactRequirementLevel::Conditional,
        _ => ArtifactRequirementLevel::Optional,
    }
}

/// Classifies a runtime artifact's product-review purpose.
pub(crate) fn purpose_for(kind: &str) -> ArtifactPurpose {
    if kind == "trace" {
        ArtifactPurpose::Debug
    } else {
        ArtifactPurpose::Review
    }
}