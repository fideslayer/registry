use serde::Deserialize;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Stop request data used by the product API server.
pub struct StopRequest {}
