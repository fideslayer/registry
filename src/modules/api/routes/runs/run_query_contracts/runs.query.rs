use serde::Deserialize;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Optional filters accepted by the Run listing operation.
pub(crate) struct ListRunsQuery {
    /// Restricts results to Runs whose Flow belongs to this System id.
    pub(crate) system_id: Option<String>,
    /// Restricts results to Runs created from this Flow id.
    pub(crate) flow_id: Option<String>,
}
