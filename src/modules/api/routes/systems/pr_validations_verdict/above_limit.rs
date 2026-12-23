//! Verdict lookup above the GitHub search limit: Runs and "not applicable" records decide, GitHub is not asked.
use std::collections::HashSet;

use sea_query::{Alias, Expr, ExprTrait, Query};

use super::super::super::record_repositories::not_applicable_repositories;
use super::super::super::storage::run_flow_of_system;
use super::super::Lookup;
use super::{ambiguous_commit, commit_verdict, too_many_repositories};
use crate::modules::api::{
    query::query_map,
    service::{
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

/// Reads the verdict above the search limit from records only. Every linked repository must be checked,
/// and GitHub is not asked, so a link with its gate on must have a record of the commit: a Run, or a
/// "not applicable" record while the workspace switch is on. A link with its gate off is answered by
/// its gate. When any gate-on link has no record, the answer fails closed. Otherwise exactly one
/// link with a record gives its verdict when that record is a Run. Any other count cannot decide.
pub(super) fn above_limit_lookup(
    state: &AppState,
    system_id: &str,
    sha: &str,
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
    let mut recorded: Vec<&SystemGithubRepository> = Vec::new();
    for link in links {
        let has_record = runs.contains(&link.repository_id) || noted.contains(&link.repository_id);
        if has_record {
            recorded.push(link);
        } else if link.effective_system(system.clone()).pr_gate_enforcement {
            // A gate-on repository without a record could hold the commit's pull request unchecked.
            return Err(too_many_repositories());
        }
    }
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
        [] | [_] => Err(too_many_repositories()),
        _ => Err(ambiguous_commit()),
    }
}
