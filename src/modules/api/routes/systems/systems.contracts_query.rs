use serde::Deserialize;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Defines the `ListSystemsQuery` internal type.
pub(crate) struct ListSystemsQuery {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: Option<String>,
}
