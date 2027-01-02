//! Links a Registry System to its GitHub repositories. Customers never paste a token here.

use crate::modules::api::service::{
    parsed_system_id,
    systems_route::{ApprovalScope, System},
    ApiError,
};

#[path = "github_repository/collection_controller.rs"]
/// HTTP handlers for the GitHub repositories of a System.
mod collection_controller;
#[path = "github_repository/controller.rs"]
/// HTTP handlers for the System GitHub repository link.
mod controller;
#[path = "github_repository/service.rs"]
/// Authorization and validation for the link.
mod service;
#[path = "github_repository/storage.rs"]
/// Persistence for the link.
mod storage;
#[path = "github_repository/lookup/app_lookup.rs"]
/// Asks the GitHub App whether it can read one repository.
mod app_lookup;
#[path = "github_repository/lookup/lookup_controller.rs"]
/// HTTP handler for the repository lookup.
mod lookup_controller;

pub(crate) use collection_controller::*;
pub(crate) use controller::*;
pub(crate) use lookup_controller::{
    __path_lookup_system_github_repository, lookup_system_github_repository,
};
#[path = "github_repository/repository_systems/handler.rs"]
/// Lists the Systems that a viewer can see for one GitHub repository.
mod repository_systems;

pub(crate) use repository_systems::*;
#[path = "github_repository/repository_links.rs"]
/// Reads the links between Systems and GitHub repositories.
mod repository_links;

pub(crate) use app_lookup::{lookup_linked_repository, GithubRepositoryLookup};
pub(crate) use repository_links::{
    load_link_for_repository, load_links, load_links_by_repository_id, load_requested_link,
    load_workspace_links_by_name,
};
pub(crate) use storage::delete_system_and_links;

#[derive(Clone, Debug, serde::Serialize, utoipa::ToSchema)]
/// GitHub repository linked to one Registry System.
pub(crate) struct SystemGithubRepository {
    /// Registry System identifier.
    pub(crate) system_id: String,
    /// GitHub numeric repository identifier, stable across renames.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
    /// PR gate enforcement of this repository. `null` uses the value of the System.
    pub(crate) pr_gate_enforcement: Option<bool>,
    /// Approval scope of this repository. `null` uses the value of the System.
    pub(crate) approval_scope: Option<ApprovalScope>,
}

impl SystemGithubRepository {
    /// Gives the System with the gate values that count for this repository.
    pub(crate) fn effective_system(&self, mut system: System) -> System {
        system.pr_gate_enforcement = self
            .pr_gate_enforcement
            .unwrap_or(system.pr_gate_enforcement);
        system.approval_scope = self.approval_scope.unwrap_or(system.approval_scope);
        system
    }
}

/// Maps a link row whose System identifier is already text.
fn link_from_row(row: &postgres::Row) -> Result<SystemGithubRepository, postgres::Error> {
    Ok(SystemGithubRepository {
        system_id: row.try_get(0)?,
        repository_id: row.try_get(1)?,
        repository: row.try_get(2)?,
        pr_gate_enforcement: row.try_get(3)?,
        approval_scope: row
            .try_get::<_, Option<bool>>(4)?
            .map(ApprovalScope::from_dismisses_stale_approvals),
    })
}

/// Parses a canonical System UUID for database predicates.
fn parsed_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    parsed_system_id(value)
}

/// Accepts a positive decimal GitHub repository id without leading zeros.
pub(crate) fn valid_repository_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 20
        && !value.starts_with('0')
        && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// Refuses a repository id that GitHub does not use.
pub(crate) fn check_repository_id(value: &str) -> Result<(), ApiError> {
    if valid_repository_id(value) {
        return Ok(());
    }
    Err(ApiError::BadRequest(
        "repository_id must be a GitHub numeric id without leading zeros".to_string(),
    ))
}

/// Accepts `owner/name` where owner is alphanumeric or hyphen and name uses GitHub's characters.
pub(crate) fn valid_repository_name(value: &str) -> bool {
    let Some((owner, name)) = value.split_once('/') else {
        return false;
    };
    (1..=39).contains(&owner.len())
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && (1..=100).contains(&name.len())
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}
