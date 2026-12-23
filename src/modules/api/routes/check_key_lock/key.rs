use std::sync::Arc;

use super::github_app_check_span::{lookup_outcome, FailureKind};
use crate::modules::api::service::{ApiError, AppState};

/// The repository id and head sha of a Run's check, read without the verdict. `Ok(None)` when the
/// Run has no GitHub context. A database or task error is returned with its kind, never hidden.
pub(crate) async fn run_commit(
    state: &Arc<AppState>,
    run_id: &str,
) -> Result<Option<(String, String)>, (FailureKind, String)> {
    let db_state = Arc::clone(state);
    let db_run_id = run_id.to_string();
    lookup_outcome(
        tokio::task::spawn_blocking(move || {
            db_state.with_db(|db| {
                let select = "SELECT github_repository_id, github_head_sha FROM runs WHERE id = $1 AND deleted_at IS NULL";
                let Some(row) = db.query_opt(select, &[&db_run_id]).map_err(ApiError::read)? else {
                    return Ok(None);
                };
                let repository_id: Option<String> = row.try_get(0)?;
                let head_sha: Option<String> = row.try_get(1)?;
                Ok(repository_id.zip(head_sha))
            })
        })
        .await,
    )
}
