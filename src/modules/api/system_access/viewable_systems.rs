use std::{
    collections::{BTreeSet, HashSet},
    time::Duration,
};

use axum::http::HeaderMap;
use futures_util::{stream, StreamExt as _, TryStreamExt as _};
use tokio::{sync::Semaphore, time::timeout};

use super::system_action_policy::can_view_system;
use super::super::{ApiError, AppState};

/// Limits the parallel Auth Service decisions of one list request.
const PARALLEL_DECISIONS: usize = 8;

/// Limits the Auth Service decisions in flight across all list requests, so
/// concurrent list requests cannot multiply the per-request limit.
static SHARED_DECISIONS: Semaphore = Semaphore::const_new(PARALLEL_DECISIONS);

/// Longest wait for a shared decision slot. shortcut: fixed 10 s, same as the Flow renderer queue; make it a setting when a deployment needs another bound.
const PERMIT_TIMEOUT: Duration = Duration::from_secs(10);

/// Returns which of the supplied Systems the caller can view.
///
/// List routes pass one id per item. Each System is decided once, in parallel,
/// so the request time does not grow with the number of items.
pub(crate) async fn viewable_system_ids<'ids>(
    state: &AppState,
    headers: &HeaderMap,
    system_ids: impl IntoIterator<Item = &'ids str>,
) -> Result<HashSet<String>, ApiError> {
    let unique: BTreeSet<String> = system_ids.into_iter().map(str::to_owned).collect();
    let decisions: Vec<(String, bool)> = stream::iter(unique)
        .map(|system_id| async move {
            let _permit = timeout(PERMIT_TIMEOUT, SHARED_DECISIONS.acquire())
                .await
                .map_err(|error| busy(&error))?
                .map_err(|error| busy(&error))?;
            let allow = can_view_system(state, headers, &system_id).await?;
            Ok::<_, ApiError>((system_id, allow))
        })
        .buffer_unordered(PARALLEL_DECISIONS)
        .try_collect()
        .await?;
    Ok(decisions
        .into_iter()
        .filter_map(|(system_id, allow)| allow.then_some(system_id))
        .collect())
}

/// The error for a decision slot that stayed busy or closed past the wait limit.
fn busy(error: &impl std::fmt::Display) -> ApiError {
    tracing::warn!(%error, "shared decision slot unavailable");
    ApiError::Configuration("access checks are busy; retry the request shortly".to_string())
}
