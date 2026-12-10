use sea_query::{Alias, OnConflict, Query};

use super::action_origin::{RecordType, WriteOrigin};
use super::query::execute;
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
                Alias::new("subject_name"),
                Alias::new("client_name"),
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
                origin.names.subject.clone().into(),
                origin.names.client.clone().into(),
                created_at.to_string().into(),
            ])
            .on_conflict(on_conflict(record))
            .to_owned(),
    )?;
    Ok(())
}

/// A later review replaces the stored review origin. Creation origins are kept.
fn on_conflict(record: RecordType) -> OnConflict {
    let mut conflict = OnConflict::columns([Alias::new("record_type"), Alias::new("record_id")]);
    match record {
        RecordType::RunReview => conflict.update_columns([
            Alias::new("channel"),
            Alias::new("credential_type"),
            Alias::new("client"),
            Alias::new("actor"),
            Alias::new("subject"),
            Alias::new("subject_name"),
            Alias::new("client_name"),
            Alias::new("created_at"),
        ]),
        _ => conflict.do_nothing(),
    };
    conflict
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
