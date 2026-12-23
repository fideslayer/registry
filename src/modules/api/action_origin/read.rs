use sea_query::{Alias, Expr, ExprTrait, Query};

use super::action_origin::{ActorNames, RecordType, WriteOrigin};
use super::query::query_optional;
use super::service::ApiError;

/// Defines the `ACTION_ORIGINS` internal constant.
pub(super) const ACTION_ORIGINS: &str = "action_origins";

/// Reads the stored origin of one record, if one was recorded. Names are never read back: the returned
/// origin always has default names, so the origin API cannot expose stored display text.
pub(crate) fn load_origin(
    db: &mut postgres::Client,
    record: RecordType,
    record_id: &str,
) -> Result<Option<WriteOrigin>, ApiError> {
    query_optional(
        db,
        Query::select()
            .columns([
                Alias::new("channel"),
                Alias::new("credential_type"),
                Alias::new("client"),
                Alias::new("actor"),
            ])
            .from(Alias::new(ACTION_ORIGINS))
            .and_where(Expr::col(Alias::new("record_type")).eq(record.as_str()))
            .and_where(Expr::col(Alias::new("record_id")).eq(record_id))
            .to_owned(),
        |row| {
            Ok(WriteOrigin {
                channel: row.try_get(0)?,
                credential_type: row.try_get(1)?,
                client: row.try_get(2)?,
                actor: row.try_get(3)?,
                names: ActorNames::default(),
            })
        },
    )
}
