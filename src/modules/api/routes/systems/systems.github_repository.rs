//! Links a Registry System to one GitHub repository. Customers never paste a token here.

use crate::modules::api::service::ApiError;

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

pub(crate) use controller::{
    __path_get_system_github_repository, __path_link_system_github_repository,
    __path_unlink_system_github_repository, get_system_github_repository,
    link_system_github_repository, unlink_system_github_repository,
};
pub(crate) use lookup_controller::{
    __path_lookup_system_github_repository, lookup_system_github_repository,
};
#[path = "github_repository/repository_links.rs"]
/// Finds the Systems linked to one GitHub repository id.
mod repository_links;

pub(crate) use app_lookup::{lookup_repository, GithubRepositoryLookup};
pub(crate) use repository_links::load_links_by_repository_id;
pub(crate) use storage::{delete_link, load_link};

#[derive(Clone, Debug, serde::Serialize, utoipa::ToSchema)]
/// GitHub repository linked to one Registry System.
pub(crate) struct SystemGithubRepository {
    /// Registry System identifier.
    pub(crate) system_id: String,
    /// GitHub numeric repository identifier, stable across renames.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
}

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
/// Request body that links a System to a GitHub repository.
pub(crate) struct LinkSystemGithubRepositoryRequest {
    /// GitHub numeric repository identifier as a string, for example `"123456"`.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
}

/// Maps a link row whose System identifier is already text.
fn link_from_row(row: &postgres::Row) -> Result<SystemGithubRepository, postgres::Error> {
    Ok(SystemGithubRepository {
        system_id: row.try_get(0)?,
        repository_id: row.try_get(1)?,
        repository: row.try_get(2)?,
    })
}

/// Parses a canonical System UUID for database predicates.
fn parsed_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))
}

/// Accepts a positive decimal GitHub repository id without leading zeros.
pub(crate) fn valid_repository_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 20
        && !value.starts_with('0')
        && value.bytes().all(|byte| byte.is_ascii_digit())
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
