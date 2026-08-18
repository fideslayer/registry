use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::service::{
    get_token_attribute_profile, put_token_attribute_profile, AppState,
};

/// Builds every token attribute profile route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route(
        "/token-attribute-profile",
        get(get_token_attribute_profile).put(put_token_attribute_profile),
    )
}
