#[path = "system_members.controller.rs"]
/// Provides internal `controller` behavior.
pub(crate) mod controller;
#[path = "system_members.service.rs"]
/// Provides internal `service` behavior.
mod service;
#[path = "membership/policy.rs"]
/// Provides System-member ownership and authorization decisions.
mod membership_policy;
#[path = "membership/principal.rs"]
/// Resolves authenticated principals for System-member operations.
mod principal;
#[path = "membership/storage.rs"]
/// Provides System-member persistence façades.
mod storage;
#[path = "members/authorization.rs"]
/// Provides persisted membership authorization decisions.
mod member_authorization;
#[path = "members/counts.rs"]
/// Provides persisted membership count queries.
mod member_counts;
#[path = "members/mutations.rs"]
/// Provides persisted membership mutations.
mod member_mutations;
#[path = "members/query.rs"]
/// Provides System-member query projections.
mod member_query;
#[path = "system_members.types.rs"]
/// Provides internal `types` behavior.
mod types;

#[cfg(test)]
pub(crate) use controller::UpsertSystemMemberRequest;
pub(crate) use controller::{list_system_members, remove_system_member, upsert_system_member};
#[cfg(test)]
pub(crate) use membership_policy::{is_final_owner_removal, validate_initial_owner};
pub(crate) use storage::{authorize_system_member, count_system_members, delete_system_member, load_system_members, save_system_member};
#[cfg(test)]
pub(crate) use storage::{authorize_system_member as authorize_system_member_for_test, load_system_members as load_system_members_for_test, save_system_member as save_system_member_for_test};
pub(crate) use types::{SystemMember, SystemMemberRole};
