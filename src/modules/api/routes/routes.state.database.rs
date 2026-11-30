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

    /// Replaces the client with a new connection when the server has closed it.
    ///
    /// Managed `PostgreSQL` closes idle connections; without this, every later query fails.
    /// The sync client only learns of a close when a query fails, so ping it first.
    ///
    /// # Errors
    ///
    /// Returns an error when the new connection fails.
    pub(crate) fn reconnect_if_closed(&mut self, database_url: &str) -> Result<(), ApiError> {
        if self.is_closed() || self.is_valid(std::time::Duration::from_secs(5)).is_err() {
            eprintln!("database connection closed; reconnecting");
            *self = Self::new(connect(database_url)?);
        }
        Ok(())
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
