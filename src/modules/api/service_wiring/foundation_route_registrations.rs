#[path = "../api.error.rs"]
/// Provides API error mapping behavior.
mod api_error;
pub(crate) use api_error::{
    error_body, refused_credential, upstream_message, ErrorCode, ErrorResponse, Resource,
};
#[path = "../routes/artifacts/artifacts.controller.rs"]
/// Provides artifact route behavior.
mod artifacts_route;
#[path = "../routes/client_auth_diagnostics/controller.rs"]
/// Provides client-auth diagnostic route behavior.
mod client_auth_diagnostics;
#[path = "../comparison/comparison.rs"]
/// Provides comparison operation behavior.
mod comparison;
#[path = "../comparison/helpers.rs"]
/// Provides comparison helper behavior.
mod comparison_helpers;
#[path = "../routes/evidence/comparison/types.rs"]
/// Provides typed comparison contracts.
mod comparison_types;
#[path = "../persistence_boundary/database_thread.rs"]
/// Provides database-thread lifecycle behavior.
mod database_thread;
#[path = "../routes/environments/environment.key.rs"]
/// Provides environment-key behavior.
mod environment_key;
#[path = "../routes/environments/environment.ref.rs"]
/// Provides environment-reference behavior.
mod environment_ref;
