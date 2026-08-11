use postgres::Client as Connection;

use crate::modules::api::service::ApiError;

/// Embedded, checked-in database migrations.
mod embedded {
    use refinery::embed_migrations;

    embed_migrations!("migrations");
}

/// Applies all checked-in database migrations to the product API database.
pub(crate) fn run(db: &mut Connection) -> Result<(), ApiError> {
    embedded::migrations::runner()
        .run(db)
        .map(|_| ())
        .map_err(|error| ApiError::Migration(error.to_string()))
}
