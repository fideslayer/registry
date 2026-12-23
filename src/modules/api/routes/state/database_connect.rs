use std::sync::Arc;
use std::time::Duration;

use postgres::Client;

use crate::modules::api::service::ApiError;

/// Connects to `PostgreSQL`, offering TLS verified against the Mozilla root store.
///
/// The URL's `sslmode` decides whether TLS is required: managed databases use
/// `sslmode=require`, while local `sslmode=disable` databases stay plain text.
///
/// # Errors
///
/// Returns an error when the TLS configuration cannot be built or the
/// connection fails.
pub(crate) fn connect(database_url: &str) -> Result<Client, ApiError> {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    #[expect(
        deprecated,
        reason = "rustls 0.23.48 deprecates the ring provider because ring has no post-quantum key exchange; this build selects ring on purpose, and moving to a post-quantum provider such as aws-lc-rs is a build choice not yet made"
    )]
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|error| ApiError::Configuration(format!("database TLS configuration: {error}")))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    let mut database: postgres::Config = database_url.parse()?;
    if database.get_connect_timeout().is_none() {
        // A reconnect holds the state lock, so it must not wait for the OS TCP timeout.
        database.connect_timeout(Duration::from_secs(10));
    }
    Ok(database.connect(tokio_postgres_rustls::MakeRustlsConnect::new(config))?)
}
