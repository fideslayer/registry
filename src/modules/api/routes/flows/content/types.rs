//! Input types for the shared Flow content layer in `content/content.rs`.
//!
//! Tags are the pre-validated `Tags` collection: request DTOs and the portable
//! transfer document validate and normalize labels at their deserialization
//! boundary, so the content layer carries them without re-normalizing.

use crate::modules::api::tags::Tags;

/// Content fields explicitly supplied by a create, update, or import request.
#[derive(Default)]
pub(crate) struct FlowContentInput {
    /// Replacement name, if supplied.
    pub(crate) name: Option<String>,
    /// Replacement instructions, if supplied.
    pub(crate) instructions: Option<String>,
    /// Replacement Mermaid source, if supplied.
    pub(crate) mermaid_flowchart: Option<String>,
    /// Replacement labels, if supplied.
    pub(crate) tags: Option<Tags>,
}

/// Caller-specific identity metadata untouched by content validation.
pub(crate) struct FlowIdentity {
    /// Flow id.
    pub(crate) id: String,
    /// Owning System id.
    pub(crate) system_id: String,
    /// Linked Report ids.
    pub(crate) report_ids: Vec<String>,
    /// Creation timestamp.
    pub(crate) created_at: String,
}

/// Content required to construct a brand-new Flow (create and import paths).
pub(crate) struct RequiredFlowContent {
    /// Flow name.
    pub(crate) name: String,
    /// Flow instructions.
    pub(crate) instructions: String,
    /// Raw Mermaid source, if supplied.
    pub(crate) mermaid_flowchart: Option<String>,
    /// Validated Flow labels.
    pub(crate) tags: Tags,
}
