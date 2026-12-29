#[path = "../routes/runs/run_crud/runs.crud.controller.rs"]
/// Provides internal `runs_crud_controller` behavior.
mod runs_crud_controller;
#[path = "../routes/runs/run_crud/runs.crud.service.rs"]
/// Provides internal `runs_crud_service` behavior.
mod runs_crud_service;
#[path = "../routes/runs/run_crud/runs.crud.authorized_access.rs"]
/// Loads CRUD Runs after applying their owning Flow's authorization policy.
pub(crate) mod runs_crud_authorized_access;
#[path = "../routes/runs/run_entry/runs.lifecycle.controller.rs"]
/// Provides internal `runs_lifecycle` behavior.
mod runs_lifecycle;
#[path = "../routes/runs/run_entry/runs.lifecycle.service.rs"]
/// Provides internal `runs_lifecycle_service` behavior.
pub(crate) mod runs_lifecycle_service;
#[path = "../routes/runs/run_lifecycle_support/runs.lifecycle.authorized_access.rs"]
/// Loads runs after applying their owning Flow's authorization policy.
mod runs_lifecycle_authorized_access;
#[path = "../routes/runs/run_list/runs.list.service.rs"]
/// Provides internal `runs_list_service` behavior.
pub(crate) mod runs_list_service;
#[path = "../routes/runs/run_entry/runs.controller.rs"]
/// Provides internal `runs_route` behavior.
mod runs_route;
#[path = "../routes/runs/run_startup/runs.startup.service.rs"]
/// Provides internal `runs_startup` behavior.
mod runs_startup;
#[path = "../routes/runs/run_status_service/runs.status.service.rs"]
/// Provides internal `runs_status` behavior.
mod runs_status;
#[path = "../routes/runs/run_startup/startup_task.rs"]
/// Builds the runtime startup task payload.
mod startup_task;
#[path = "../routes/settings/settings.controller.rs"]
/// Provides internal `settings_route` behavior.
pub(crate) mod settings_route;
#[path = "../routes/settings/settings.service.rs"]
/// Provides internal `settings_service` behavior.
mod settings_service;
#[path = "../routes/settings/settings.types.rs"]
/// Provides internal `settings_types` behavior.
mod settings_types;
#[path = "../routes/storage/mod.rs"]
/// Provides internal `storage_service` behavior.
mod storage_service;
include!("access_registrations.rs");
#[path = "../routes/system_members/mod.rs"]
/// Provides internal `system_members` behavior.
mod system_members;
#[path = "../routes/systems/create/create.rs"]
/// Provides the Systems creation compatibility facade.
pub(crate) mod systems_create;
#[path = "../routes/systems/create/identity.rs"]
/// Provides generated identity construction for Systems creation.
mod systems_create_identity;
#[path = "../routes/systems/create/validation.rs"]
/// Provides request-field validation for Systems creation.
mod systems_create_validation;
#[path = "../routes/systems/systems.repository.rs"]
/// Provides internal `systems_repository` behavior.
pub(crate) mod systems_repository;
#[path = "../routes/systems/systems.contracts.rs"]
/// Provides typed contracts for Systems route operations.
mod systems_contracts;
#[path = "../routes/systems/systems.controller.rs"]
/// Provides internal `systems_route` behavior.
mod systems_route;
#[path = "../routes/systems/systems_service/service.rs"]
/// Provides internal `systems_service` behavior.
pub(crate) mod systems_service;
#[path = "../routes/token_attribute_profile/controller.rs"]
/// Provides internal `token_attribute_profile` behavior.
mod token_attribute_profile;
#[path = "../routes/evidence/trace.types.rs"]
/// Provides internal `trace_types` behavior.
mod trace_types;
#[path = "../scoped_registry_token/scoped_registry_token.rs"]
/// Verifies the scoped registry token that Auth Service issues per workspace.
pub(crate) mod scoped_registry_token;
#[path = "../user_management_wiring/user_management.rs"]
/// Provides internal `user_management` behavior.
mod user_management;
#[path = "../user_management_wiring/user_management_settings.rs"]
/// Provides internal `user_management_settings` behavior.
mod user_management_settings;
#[path = "../routes/run_suites/run_suites.requirements.rs"]
/// Provides internal `Run Suites_requirements` behavior.
mod run_suites_requirements;
#[path = "../routes/run_suites/run_suites.shared.rs"]
/// Provides internal `Run Suites_shared` behavior.
pub(crate) mod run_suites_shared;
#[path = "../service_registrations/run_suite.rs"]
#[doc = "Registers named `RunSuite` route responsibilities."] mod run_suite_registrations;
