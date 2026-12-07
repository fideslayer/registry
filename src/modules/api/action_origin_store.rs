use sea_query::{Alias, Expr, ExprTrait, Query};

use super::action_origin::{RecordType, WriteOrigin};
use super::query::{execute, query_optional};
use super::service::{ApiError, AppState};

/// Defines the `ACTION_ORIGINS` internal constant.
const ACTION_ORIGINS: &str = "action_origins";

/// Stores the origin of one record. Only this module writes the table.
pub(crate) fn insert_origin(
    db: &mut postgres::Client,
    record: RecordType,
    record_id: &str,
    subject: &str,
    origin: &WriteOrigin,
    created_at: &str,
) -> Result<(), ApiError> {
    execute(
        db,
        Query::insert()
            .into_table(Alias::new(ACTION_ORIGINS))
            .columns([
                Alias::new("record_type"),
                Alias::new("record_id"),
                Alias::new("channel"),
                Alias::new("credential_type"),
                Alias::new("client"),
                Alias::new("actor"),
                Alias::new("subject"),
                Alias::new("created_at"),
            ])
            .values_panic([
                record.as_str().into(),
                record_id.to_string().into(),
                origin.channel.clone().into(),
                origin.credential_type.clone().into(),
                origin.client.clone().into(),
                origin.actor.clone().into(),
                subject.to_string().into(),
                created_at.to_string().into(),
            ])
            .to_owned(),
    )?;
    Ok(())
}

/// Reads the stored origin of one record, if one was recorded.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "read path used by get handlers in PR 2b-ii")
)]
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
            })
        },
    )
}

/// Records the origin of one write in its own database call.
pub(crate) fn record_origin(
    state: &AppState,
    record: RecordType,
    record_id: &str,
    subject: &str,
    origin: &WriteOrigin,
    created_at: &str,
) -> Result<(), ApiError> {
    state.with_db(|db| insert_origin(db, record, record_id, subject, origin, created_at))
}
