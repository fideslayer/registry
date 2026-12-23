use std::collections::{BTreeSet, HashSet};

use axum::http::HeaderMap;
use futures_util::{stream, StreamExt as _, TryStreamExt as _};
use tokio::sync::Semaphore;

use super::system_action_policy::can_view_system;
use super::super::{ApiError, AppState};

/// Limits the parallel Auth Service decisions of one list request.
const PARALLEL_DECISIONS: usize = 8;

/// Limits the Auth Service decisions in flight across all list requests, so
/// concurrent list requests cannot multiply the per-request limit.
static SHARED_DECISIONS: Semaphore = Semaphore::const_new(PARALLEL_DECISIONS);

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
            let _permit = SHARED_DECISIONS
                .acquire()
                .await
                .expect("shared decision semaphore is never closed");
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
