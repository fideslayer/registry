use sea_query::{Alias, Expr, ExprTrait, Query};

use super::action_origin::{actor_via, RecordType};
use super::action_origin_client_label::THIRD_PARTY_MCP_CLIENT_LABEL;
use super::action_origin_owner_name::owner_name_in_workspace;
use super::action_origin_read::ACTION_ORIGINS;
use super::query::query_optional;
use super::service::{load_run, ApiError};

/// Who made one recorded write: the verified user id and whether a person or an agent acted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecordActor {
    /// Stable user id the gateway verified for the write.
    pub(crate) subject: String,
    /// `person`, `agent`, or `None` when the channel is unknown.
    pub(crate) via: Option<&'static str>,
    /// The person's name for `person`, the fixed label `Third-party MCP client` for `agent`; null otherwise.
    pub(crate) display_name: Option<String>,
    /// The person's own name, kept for an agent too: it names whose approval the agent holds.
    pub(crate) subject_name: Option<String>,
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
            let owner_name = subject_name.clone();
            let display_name = match via {
                Some("person") => subject_name,
                // A row written elsewhere may hold a client-chosen name; an agent is only ever shown as the fixed label.
                Some("agent") => client_name.map(|_| THIRD_PARTY_MCP_CLIENT_LABEL.to_string()),
                _ => None,
            };
            Ok(RecordActor {
                subject: row.try_get(0)?,
                via,
                display_name,
                subject_name: owner_name,
            })
        },
    )
}

/// Reads who started a Run and who recorded its review, when each was recorded.
/// An agent review with no name of its own takes its owner's name from the same Workspace.
/// A Run without a review decision has no review actor, even when an earlier review row remains.
pub(crate) fn load_run_actors(
    db: &mut postgres::Client,
    run_id: &str,
) -> Result<(Option<RecordActor>, Option<RecordActor>), ApiError> {
    let start = load_record_actor(db, RecordType::Run, run_id)?;
    let reviewed = load_run(db, run_id)?.is_some_and(|stored| stored.run.review_decision.is_some());
    let mut review = if reviewed {
        load_record_actor(db, RecordType::RunReview, run_id)?
    } else {
        None
    };
    if let Some(actor) = review
        .as_mut()
        .filter(|actor| actor.via == Some("agent") && actor.subject_name.is_none())
    {
        // The review is already saved; a failed name lookup must not fail the Run response.
        actor.subject_name = match owner_name_in_workspace(db, run_id, &actor.subject) {
            Ok(name) => name,
            Err(error) => {
                tracing::warn!(%run_id, cause = %error, "owner name lookup failed; review shows no name");
                None
            }
        };
    }
    Ok((start, review))
}
