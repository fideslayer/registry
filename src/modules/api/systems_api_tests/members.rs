use super::*;

#[path = "../system_members/test_support.rs"]
/// Provides System-member test fixtures and database seeding.
mod system_members_test_support;
use system_members_test_support::*;

#[path = "../system_members/role_persistence_tests.rs"]
/// Verifies System-member persistence by role.
mod system_members_role_persistence_tests;

#[path = "../system_members/access_policy_tests.rs"]
/// Verifies System-member authorization policy.
mod system_members_access_policy_tests;

#[path = "../system_members/endpoint_authorization_tests.rs"]
/// Verifies System-member endpoint authorization.
mod system_members_endpoint_authorization_tests;
