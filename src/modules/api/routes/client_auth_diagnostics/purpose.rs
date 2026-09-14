use serde::Deserialize;

/// Token audiences classified by their application role, without arbitrary client text.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TokenPurpose {
    /// Product API token acquisition.
    Api,
    /// Assistant MCP token acquisition.
    Assistant,
}

impl TokenPurpose {
    /// Returns the stable log representation.
    pub(crate) const fn as_str(&self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Assistant => "assistant",
        }
    }
}
