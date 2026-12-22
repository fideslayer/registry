use crate::modules::api::service::mermaid_flowchart::MermaidFlowchart;
use crate::modules::api::tags::Tags;
use serde::Deserialize;

/// Shortest accepted value for a supplied `name` or `instructions`; drives both the schema and `validate`.
const MIN_LEN: usize = 1;
// shortcut: the schema literals `min_length = 1` are not linked to MIN_LEN, only MIN_LEN is pinned to 1; upgrade when utoipa accepts a const.
const _: () = assert!(MIN_LEN == 1, "update the min_length literal in UpdateFlowRequest");

#[cfg(test)]
#[path = "update.request_tests.rs"]
mod tests;

#[derive(Debug, Default, Deserialize, utoipa::ToSchema)]
/// Partial update request for one persisted Flow.
pub(crate) struct UpdateFlowRequest {
    /// Optional replacement human-readable Flow name.
    #[serde(default)]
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
    pub(crate) tags: Option<Tags>,
    /// Optional System of the same workspace to move the Flow to. The Flow keeps its id and its Runs.
    /// It needs edit permission on both Systems. The answer is 409 with the cause when an unfinished
    /// Run uses an environment of the present System, when the target System has a Flow with the same
    /// name, or when the target System lacks an evidence rule that covers the Flow.
    #[serde(default)]
    pub(crate) system_id: Option<String>,
}

/// Formats one failed length check with the same text the validify-based validation used to produce.
fn length_error(field: &str, actual: usize) -> String {
    format!(
        "Validation error: {{ code: length location: /{field}, field: {field}, message: , params: {{\"min\": Number({MIN_LEN}), \"actual\": Number({actual})}} }}\n"
    )
}

/// Formats one failed blank-check with the same text the validify-based validation used to produce.
fn required_error(field: &str) -> String {
    format!("Validation error: {{ code: required location: /{field}, field: {field}, message: , params: {{}} }}\n")
}

impl UpdateFlowRequest {
    /// Trims the name and rejects supplied blank names or instructions; source whitespace is kept.
    pub(crate) fn validate(&mut self) -> Result<(), String> {
        let mut errors = String::new();
        if let Some(name) = &mut self.name {
            *name = name.trim().to_string();
            if name.chars().count() < MIN_LEN {
                errors.push_str(&length_error("name", name.chars().count()));
            }
        }
        if let Some(source) = &self.instructions {
            if source.chars().count() < MIN_LEN {
                errors.push_str(&length_error("instructions", source.chars().count()));
            }
            if source.trim().is_empty() {
                errors.push_str(&required_error("instructions"));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
