use crate::modules::api::service::mermaid_flowchart::MermaidFlowchart;
use serde::Deserialize;
use validify::Validify;

/// Rejects blank instructions without normalizing meaningful source whitespace.
fn non_blank_instructions(value: &str) -> Result<(), validify::ValidationError> {
    if value.trim().is_empty() {
        return Err(validify::ValidationError::new_field("required"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "update.request_tests.rs"]
mod tests;

#[derive(Debug, Deserialize, utoipa::ToSchema, Validify)]
/// Partial update request for one persisted Flow.
pub(crate) struct UpdateFlowRequest {
    /// Optional replacement human-readable Flow name.
    #[serde(default)]
    #[modify(trim)]
    #[validate(length(min = 1))]
    #[schema(min_length = 1)]
    pub(crate) name: Option<String>,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `instructions` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. Before authoring `instructions`, list the authorized
    /// workspace's existing Flows. In an MCP client, call `registry__list_flows`; when a requested
    /// prerequisite (such as sign-in, email OTP, setup, or navigation) has an existing Flow, compose
    /// it with its exact `/flow-name` token rather than replacing it with generic prose. For example,
    /// start a Flow with `/login-email-otp` before its follow-on instructions. The reference is a
    /// Flow-composition token, not a URL. Do not add target URLs, hostnames, ports, deployment names,
    /// credentials, or execution location. The selected Registry-owned Environment supplies
    /// target-specific access instructions when a Run is created.
    #[serde(default)]
    #[validate(length(min = 1), custom(non_blank_instructions))]
    #[schema(min_length = 1)]
    pub(crate) instructions: Option<String>,
    #[cfg_attr(
        not(test),
        expect(
            clippy::missing_docs_in_private_items,
            reason = "The shared type owns the schema description; field docs override it."
        )
    )]
    #[serde(default)]
    pub(crate) mermaid_flowchart: Option<MermaidFlowchart>,
    /// Optional replacement active Report identifiers owned by the Flow System.
    #[serde(default)]
    pub(crate) report_ids: Option<Vec<String>>,
    /// Optional replacement user-assigned Flow labels.
    #[serde(default)]
    #[schema(max_items = 20, min_items = 0)]
    pub(crate) tags: Option<Vec<String>>,
}
