use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
/// Health response data used by the product API server.
pub struct HealthResponse {
    /// Ok value for this API data type.
    ok: bool,
    /// Service value for this API data type.
    service: &'static str,
}

/// Health operation for the product API server.
pub(crate) async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "api",
    })
}
