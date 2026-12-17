use serde::{Deserialize, Serialize};

use crate::modules::api::action_origin::WriteOrigin;
use crate::modules::api::action_origin_actor_read::RecordActor;
use crate::modules::api::service::Run;

/// Who started and who reviewed a Run. Every field is null for Runs recorded before actors were stored.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct RunActorFields {
    /// Stable user id that started the Run.
    pub(crate) started_by: Option<String>,
    /// `person` or `agent`; null when the start channel is unknown.
    pub(crate) started_via: Option<String>,
    /// The starter's name for `person`, or the fixed label `Third-party MCP client` for `agent`; null when not sent.
    pub(crate) started_display_name: Option<String>,
    /// Stable user id that recorded the review.
    pub(crate) reviewed_by: Option<String>,
    /// `person` or `agent`; null when the review channel is unknown.
    pub(crate) reviewed_via: Option<String>,
    /// The reviewer's name for `person`, or the fixed label `Third-party MCP client` for `agent`; null when not sent.
    pub(crate) reviewed_display_name: Option<String>,
}

impl RunActorFields {
    /// Builds the fields from the recorded start and review actors.
    pub(crate) fn new(actors: (Option<RecordActor>, Option<RecordActor>)) -> Self {
        let (started_by, started_via, started_display_name) = split_actor(actors.0);
        let (reviewed_by, reviewed_via, reviewed_display_name) = split_actor(actors.1);
        Self {
            started_by,
            started_via,
            started_display_name,
            reviewed_by,
            reviewed_via,
            reviewed_display_name,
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
    /// The saved plan of the Run; omitted until the agent saves one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) plan: Option<crate::modules::api::service::RunPlan>,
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
            plan: None,
        }
    }

    /// Attaches the saved plan of the Run.
    pub(crate) fn with_plan(mut self, plan: Option<crate::modules::api::service::RunPlan>) -> Self {
        self.plan = plan;
        self
    }
}

/// Splits a recorded actor into its id, its `via` value and its display name.
fn split_actor(actor: Option<RecordActor>) -> (Option<String>, Option<String>, Option<String>) {
    actor.map_or((None, None, None), |actor| {
        (
            Some(actor.subject),
            actor.via.map(str::to_string),
            actor.display_name,
        )
    })
}
