use serde::Serialize;

use crate::modules::api::action_origin::WriteOrigin;
use crate::modules::api::service::Run;

/// A Run response with how the write that produced it arrived.
#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct RunResponse {
    /// The Run, flattened so existing clients keep the same fields.
    #[serde(flatten)]
    pub(crate) run: Run,
    /// How the write arrived.
    pub(crate) origin: WriteOrigin,
}
