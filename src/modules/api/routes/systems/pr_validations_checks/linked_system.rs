use std::ops::ControlFlow;

use super::{commit::verdict_for_commit, service::Lookup};
use crate::modules::api::service::{
    systems_route::System, systems_service::load_system,
    systems_service::system_github_repository::load_link_for_repository, ApiError, AppState,
};

/// Loads the linked System once and reads the verdict of the commit itself.
/// Breaks with `NotLinked`, `EnforcementOff` or `Found`; continues with the System otherwise.
/// That System has the gate values of the linked repository, so each later step uses them.
pub(super) fn direct_verdict(
    state: &AppState,
    system_id: &str,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<ControlFlow<Lookup, System>, ApiError> {
    let Some(link) = load_link_for_repository(state, system_id, repository_id)? else {
        let repository = repository.to_string();
        return Ok(ControlFlow::Break(Lookup::NotLinked { repository }));
    };
    let system = load_system(state, system_id)?.ok_or(ApiError::NotFound)?;
    let system = link.effective_system(system);
    if !system.pr_gate_enforcement {
        let repository = Some(repository.to_string());
        return Ok(ControlFlow::Break(Lookup::EnforcementOff(repository)));
    }
    let approval = system.pr_gate_approval;
    let found = verdict_for_commit(state, system_id, repository_id, sha, approval)?;
    Ok(found.map_or(ControlFlow::Continue(system), |validation| {
        ControlFlow::Break(Lookup::Found(validation))
    }))
}
