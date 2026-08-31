use std::ops::{Deref, DerefMut};

use postgres::Client;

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