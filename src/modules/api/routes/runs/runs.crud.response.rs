use serde::Serialize;

use super::Run;
use crate::modules::api::action_origin::WriteOrigin;

/// A created Run with how the request that created it arrived.
#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct CreatedRunResponse {
    /// The created Run, flattened so existing clients keep the same fields.
    #[serde(flatten)]
    pub(crate) run: Run,
    /// How the create request arrived.
    pub(crate) origin: WriteOrigin,
}
