/// Builds the canonical versioned product API routes.
fn product_api_routes() -> Router<Arc<AppState>> {
    Router::new()
        .merge(client_auth_diagnostics::router().with_state::<Arc<AppState>>(()))
        .merge(flows::router())
        .merge(reports::router())
        .merge(runs::router())
        .merge(settings::router())
        .merge(workspaces::router())
        .merge(systems::router())
        .merge(token_attribute_profile::router())
        .merge(validations::router())
}
