//! Verdict lookup above the GitHub search limit: Runs and "not applicable" records decide first.
use std::collections::HashSet;

use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::super::record_repositories::not_applicable_repositories;
use super::super::super::storage::run_flow_of_system;
use super::super::Lookup;
use super::{ambiguous_commit, carried_lookup, commit_verdict, too_many_repositories};
use crate::modules::api::{
    query::query_map,
    service::{
        github_app_auth::GithubAppConfig,
        settings_route::validation_store::load_switch,
        systems_service::{load_system, system_github_repository::SystemGithubRepository},
        ApiError, AppState,
    },
};

/// Lists the ids, among `repository_ids`, of the repositories whose non-deleted Runs of the System
/// record one commit.
fn run_repositories(
    state: &AppState,
    system_id: &str,
    repository_ids: &[String],
    head_sha: &str,
) -> Result<HashSet<String>, ApiError> {
    let select = Query::select()
        .distinct()
        .column(Alias::new("github_repository_id"))
        .from(Alias::new("runs"))
        .and_where(Expr::col(Alias::new("github_head_sha")).eq(head_sha))
        .and_where(Expr::col(Alias::new("github_repository_id")).is_in(repository_ids.to_vec()))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .and_where(Expr::exists(run_flow_of_system(system_id)))
        .to_owned();
    let repositories =
        state.with_db(|db| query_map(db, select, |row| row.try_get::<_, String>(0)))?;
    Ok(repositories.into_iter().collect())
}

/// Reads the verdict above the search limit. A link counts when it has a Run of the commit, or a
/// "not applicable" record while the workspace switch is on. One counted link with a Run gives its
/// verdict. With no counted link, GitHub is asked only about the links that can carry an approval.
pub(super) async fn above_limit_lookup(
    state: &AppState,
    system_id: &str,
    sha: &str,
    app: Option<&GithubAppConfig>,
    links: &[SystemGithubRepository],
) -> Result<Lookup, ApiError> {
    let system = load_system(state, system_id)?.ok_or(ApiError::NotFound)?;
    let switch_on = state.with_db(|db| load_switch(db, &system.workspace_id))?;
    let repository_ids: Vec<String> = links.iter().map(|link| link.repository_id.clone()).collect();
    let runs = run_repositories(state, system_id, &repository_ids, sha)?;
    let noted = if switch_on {
        not_applicable_repositories(state, system_id, &repository_ids, None, sha)?
    } else {
        HashSet::new()
    };
    let recorded: Vec<&SystemGithubRepository> = links
        .iter()
        .filter(|link| runs.contains(&link.repository_id) || noted.contains(&link.repository_id))
        .collect();
    match recorded.as_slice() {
        [only] if runs.contains(&only.repository_id) => commit_verdict(
            state,
            system_id,
            &only.repository,
            &only.repository_id,
            sha,
            None,
            None,
        ),
        [] => carried_lookup(state, system_id, sha, app, &system, links).await,
        [_] => Err(too_many_repositories()),
        _ => Err(ambiguous_commit()),
    }
}
