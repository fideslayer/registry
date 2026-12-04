use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::service::{
    get_environment_settings, update_environment_settings, AppState,
};

/// Builds every Settings-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route(
        "/settings/environments",
        get(get_environment_settings).put(update_environment_settings),
    )
}
