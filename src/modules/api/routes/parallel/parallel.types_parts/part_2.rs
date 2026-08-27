#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Parent review verdict after merging child-agent evidence.
pub enum ParentVerdict {
    /// All credible child evidence supports passing the flow.
    Pass,
    /// One or more credible child agents found a product blocker.
    Blocked,
    /// Child evidence is incomplete or runtime-constrained.
    Degraded,
    /// Child evidence contradicts and needs a human reviewer.
    NeedsHumanReview,
}
