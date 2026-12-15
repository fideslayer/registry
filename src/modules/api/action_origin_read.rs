use sea_query::{Alias, Expr, ExprTrait, Query};

use super::action_origin::{actor_via, ActorNames, RecordType, WriteOrigin};
use super::query::query_optional;
use super::service::ApiError;

/// Defines the `ACTION_ORIGINS` internal constant.
const ACTION_ORIGINS: &str = "action_origins";

/// Reads the stored origin of one record, if one was recorded.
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

/// Who made one recorded write: the verified user id and whether a person or an agent acted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecordActor {
    /// Stable user id the gateway verified for the write.
    pub(crate) subject: String,
    /// `person`, `agent`, or `None` when the channel is unknown.
    pub(crate) via: Option<&'static str>,
    /// The person's name for `person`, the client name for `agent`; null otherwise.
    pub(crate) display_name: Option<String>,
}

/// Reads who made one record's write, if one was recorded.
pub(crate) fn load_record_actor(
    db: &mut postgres::Client,
    record: RecordType,
    record_id: &str,
) -> Result<Option<RecordActor>, ApiError> {
    query_optional(
        db,
        Query::select()
            .columns([
                Alias::new("subject"),
                Alias::new("channel"),
                Alias::new("subject_name"),
                Alias::new("client_name"),
            ])
            .from(Alias::new(ACTION_ORIGINS))
            .and_where(Expr::col(Alias::new("record_type")).eq(record.as_str()))
            .and_where(Expr::col(Alias::new("record_id")).eq(record_id))
            .to_owned(),
        |row| {
            let channel: String = row.try_get(1)?;
            let via = actor_via(&channel);
            let subject_name: Option<String> = row.try_get(2)?;
            let client_name: Option<String> = row.try_get(3)?;
            let display_name = match via {
                Some("person") => subject_name,
                Some("agent") => client_name,
                _ => None,
            };
            Ok(RecordActor {
                subject: row.try_get(0)?,
                via,
                display_name,
            })
        },
    )
}

/// Reads who started a Run and who recorded its review, when each was recorded.
pub(crate) fn load_run_actors(
    db: &mut postgres::Client,
    run_id: &str,
) -> Result<(Option<RecordActor>, Option<RecordActor>), ApiError> {
    Ok((
        load_record_actor(db, RecordType::Run, run_id)?,
        load_record_actor(db, RecordType::RunReview, run_id)?,
    ))
}
