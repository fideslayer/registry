use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};

use crate::modules::api::service::{
    create_validation, list_validations, start_validation_runs, AppState,
};

/// Builds every Validation-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/release-checks",
            get(list_validations).post(create_validation),
        )
        .route(
            "/validations",
            get(list_validations).post(create_validation),
        )
        .route("/validations/start", post(start_validation_runs))
}
