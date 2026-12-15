use serde::{Deserialize, Serialize};

use crate::modules::api::action_origin::WriteOrigin;
use crate::modules::api::action_origin_read::RecordActor;
use crate::modules::api::service::Run;

/// Who started and who reviewed a Run. Every field is null for Runs recorded before actors were stored.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct RunActorFields {
    /// Stable user id that started the Run.
    pub(crate) started_by: Option<String>,
    /// `person` or `agent`; null when the start channel is unknown.
    pub(crate) started_via: Option<String>,
    /// Display name of the starter; always null until the gateway supplies a verified name.
    pub(crate) started_display_name: Option<String>,
    /// Stable user id that recorded the review.
    pub(crate) reviewed_by: Option<String>,
    /// `person` or `agent`; null when the review channel is unknown.
    pub(crate) reviewed_via: Option<String>,
    /// Display name of the reviewer; always null until the gateway supplies a verified name.
    pub(crate) reviewed_display_name: Option<String>,
}

impl RunActorFields {
    /// Builds the fields from the recorded start and review actors.
    pub(crate) fn new(actors: (Option<RecordActor>, Option<RecordActor>)) -> Self {
        let (started_by, started_via) = split_actor(actors.0);
        let (reviewed_by, reviewed_via) = split_actor(actors.1);
        Self {
            started_by,
            started_via,
            started_display_name: None,
            reviewed_by,
            reviewed_via,
            reviewed_display_name: None,
        }
    }
}

/// A Run response with how the write that produced it arrived, and who started and reviewed it.
#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct RunResponse {
    /// The Run, flattened so existing clients keep the same fields.
    #[serde(flatten)]
    pub(crate) run: Run,
    /// How the write arrived.
    pub(crate) origin: WriteOrigin,
    /// Who started and reviewed the Run.
    #[serde(flatten)]
    pub(crate) actors: RunActorFields,
}

impl RunResponse {
    /// Builds the response from the Run, its write origin, and the recorded start and review actors.
    pub(crate) fn new(
        run: Run,
        origin: WriteOrigin,
        actors: (Option<RecordActor>, Option<RecordActor>),
    ) -> Self {
        Self {
            run,
            origin,
            actors: RunActorFields::new(actors),
        }
    }
}

/// Splits a recorded actor into its id and its `via` value.
fn split_actor(actor: Option<RecordActor>) -> (Option<String>, Option<String>) {
    actor.map_or((None, None), |actor| {
        (Some(actor.subject), actor.via.map(str::to_string))
    })
}
