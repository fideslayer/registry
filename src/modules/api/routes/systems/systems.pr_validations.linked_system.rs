use std::ops::ControlFlow;

use super::{commit::verdict_for_commit, service::Lookup};
use crate::modules::api::service::{
    systems_route::System, systems_service::load_system,
    systems_service::run_plans::service::planning_plan_exists,
    systems_service::system_github_repository::load_link, ApiError, AppState,
};

/// Loads the linked System once and reads the verdict of the commit itself.
/// Breaks with `NotLinked`, `EnforcementOff`, `Found` or `Planning`; continues with the System otherwise.
pub(super) fn direct_verdict(
    state: &AppState,
    system_id: &str,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<ControlFlow<Lookup, System>, ApiError> {
    let linked = load_link(state, system_id)?;
    if linked.is_none_or(|link| link.repository_id != repository_id) {
        let repository = repository.to_string();
        return Ok(ControlFlow::Break(Lookup::NotLinked { repository }));
    }
    let system = load_system(state, system_id)?.ok_or(ApiError::NotFound)?;
    if !system.pr_gate_enforcement {
        return Ok(ControlFlow::Break(Lookup::EnforcementOff));
    }
    let approval = system.pr_gate_approval;
    if let Some(validation) = verdict_for_commit(state, system_id, repository_id, sha, approval)? {
        return Ok(ControlFlow::Break(Lookup::Found(validation)));
    }
    if planning_plan_exists(state, system_id, repository_id, sha)? {
        return Ok(ControlFlow::Break(Lookup::Planning));
    }
    Ok(ControlFlow::Continue(system))
}
