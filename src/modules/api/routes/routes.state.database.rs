use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use postgres::Client;

use crate::modules::api::service::ApiError;

/// A synchronous `PostgreSQL` client whose teardown is kept off Tokio runtime threads.
pub(crate) struct DatabaseConnection(Option<Client>);

impl DatabaseConnection {
    /// Creates a database connection wrapper.
    pub(crate) const fn new(client: Client) -> Self {
        Self(Some(client))
    }
}

impl Deref for DatabaseConnection {
    type Target = Client;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref().expect("database connection is present")
    }
}

impl DerefMut for DatabaseConnection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.as_mut().expect("database connection is present")
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "DatabaseConnection has no pinned state"
)]
impl Drop for DatabaseConnection {
    fn drop(&mut self) {
        if let Some(client) = self.0.take() {
            std::mem::drop(std::thread::spawn(move || drop(client)).join());
        }
    }
}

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
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|error| ApiError::Configuration(format!("database TLS configuration: {error}")))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    Ok(Client::connect(
        database_url,
        tokio_postgres_rustls::MakeRustlsConnect::new(config),
    )?)
}
