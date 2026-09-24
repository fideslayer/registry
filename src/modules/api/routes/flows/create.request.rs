use crate::modules::api::service::mermaid_flowchart::MermaidFlowchart;
use serde::Deserialize;

#[cfg(test)]
#[path = "create.request_tests.rs"]
mod tests;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Create flow request data used by the product API server.
pub(crate) struct CreateFlowRequest {
    /// Owning System id for this Flow.
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `instructions` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. Before authoring `instructions`, list the authorized
    /// workspace's existing Flows. In an MCP client, call `registry__list_flows`; when a requested
    /// prerequisite (such as sign-in, email OTP, setup, or navigation) has an existing Flow, compose
    /// it with its exact `/flow-name` token rather than replacing it with generic prose. For example,
    /// start a Flow with `/login-email-otp` before its follow-on instructions. The reference is a
    /// Flow-composition token, not a URL. Do not include target URLs, hostnames, ports, deployment
    /// names, credentials, or execution location. The selected Registry-owned Environment supplies
    /// target-specific access instructions when a Run is created.
    pub(crate) instructions: String,
    #[cfg_attr(
        not(test),
        expect(
            clippy::missing_docs_in_private_items,
            reason = "The shared type owns the schema description; field docs override it."
        )
    )]
    #[schema(schema_with = optional_mermaid_schema)]
    pub(crate) mermaid_flowchart: Option<MermaidFlowchart>,
    /// Active Report identifiers owned by the same System as this Flow.
    #[serde(default)]
    pub(crate) report_ids: Vec<String>,
    /// User-assigned labels for finding and grouping reusable Flows.
    #[serde(default)]
    #[schema(max_items = 20, min_items = 0)]
    pub(crate) tags: Vec<String>,
}

/// Preserves create-request length annotations while referencing the shared source schema.
fn optional_mermaid_schema() -> utoipa::openapi::schema::OneOfBuilder {
    use utoipa::openapi::schema::{AllOfBuilder, ObjectBuilder, OneOfBuilder, Type};
    use utoipa::openapi::Ref;

    OneOfBuilder::new()
        .item(ObjectBuilder::new().schema_type(Type::Null))
        .item(
            AllOfBuilder::new()
                .item(Ref::from_schema_name("MermaidFlowchart"))
                .item(
                    ObjectBuilder::new()
                        .schema_type(Type::String)
                        .min_length(Some(1))
                        .max_length(Some(20480)),
                ),
        )
}
