#[path = "routes/runs/runs.crud.controller.rs"]
/// Provides internal `runs_crud_controller` behavior.
mod runs_crud_controller;
#[path = "routes/runs/runs.crud.service.rs"]
/// Provides internal `runs_crud_service` behavior.
mod runs_crud_service;
#[path = "routes/runs/runs.lifecycle.controller.rs"]
/// Provides internal `runs_lifecycle` behavior.
mod runs_lifecycle;
#[path = "routes/runs/runs.lifecycle.service.rs"]
/// Provides internal `runs_lifecycle_service` behavior.
mod runs_lifecycle_service;
#[path = "routes/runs/runs.lifecycle.authorized_access.rs"]
/// Loads runs after applying their owning Flow's authorization policy.
mod runs_lifecycle_authorized_access;
#[path = "routes/runs/runs.list.service.rs"]
/// Provides internal `runs_list_service` behavior.
pub(crate) mod runs_list_service;
#[path = "routes/runs/runs.controller.rs"]
/// Provides internal `runs_route` behavior.
mod runs_route;
#[path = "routes/runs/runs.startup.service.rs"]
/// Provides internal `runs_startup` behavior.
mod runs_startup;
#[path = "routes/runs/runs.status.service.rs"]
/// Provides internal `runs_status` behavior.
mod runs_status;
#[path = "routes/runs/startup_task.rs"]
/// Builds the runtime startup task payload.
mod startup_task;
#[path = "routes/settings/settings.controller.rs"]
/// Provides internal `settings_route` behavior.
mod settings_route;
#[path = "routes/settings/settings.service.rs"]
/// Provides internal `settings_service` behavior.
mod settings_service;
#[path = "routes/settings/settings.types.rs"]
/// Provides internal `settings_types` behavior.
mod settings_types;
#[path = "routes/storage/mod.rs"]
/// Provides internal `storage_service` behavior.
mod storage_service;
#[path = "system_access.rs"]
/// Provides internal `system_access` behavior.
mod system_access;
#[path = "routes/system_members/mod.rs"]
/// Provides internal `system_members` behavior.
mod system_members;
#[path = "routes/systems/systems.create.rs"]
/// Provides the Systems creation compatibility facade.
pub(crate) mod systems_create;
#[path = "routes/systems/systems.create.identity.rs"]
/// Provides generated identity construction for Systems creation.
mod systems_create_identity;
#[path = "routes/systems/systems.create.validation.rs"]
/// Provides request-field validation for Systems creation.
mod systems_create_validation;
#[path = "routes/systems/systems.repository.rs"]
/// Provides internal `systems_repository` behavior.
pub(crate) mod systems_repository;
#[path = "routes/systems/systems.contracts.rs"]
/// Provides typed contracts for Systems route operations.
mod systems_contracts;
#[path = "routes/systems/systems.controller.rs"]
/// Provides internal `systems_route` behavior.
mod systems_route;
#[path = "routes/systems/systems.service.rs"]
/// Provides internal `systems_service` behavior.
pub(crate) mod systems_service;
#[path = "routes/token_attribute_profile/controller.rs"]
/// Provides internal `token_attribute_profile` behavior.
mod token_attribute_profile;
#[path = "routes/evidence/trace.types.rs"]
/// Provides internal `trace_types` behavior.
mod trace_types;
#[path = "user_management.rs"]
/// Provides internal `user_management` behavior.
mod user_management;
#[path = "user_management.settings.rs"]
/// Provides internal `user_management_settings` behavior.
mod user_management_settings;
#[path = "routes/run_suites/create/controller.rs"]
/// Provides internal `Run Suites_create_controller` behavior.
mod run_suites_create_controller;
#[path = "routes/run_suites/create/service.rs"]
/// Provides internal `Run Suites_create_service` behavior.
mod run_suites_create_service;
#[path = "routes/run_suites/list/controller.rs"]
/// Provides internal `Run Suites_list_controller` behavior.
mod run_suites_list_controller;
#[path = "routes/run_suites/list/service.rs"]
/// Provides internal `Run Suites_list_service` behavior.
mod run_suites_list_service;
#[path = "routes/run_suites/run_suites.requirements.rs"]
/// Provides internal `Run Suites_requirements` behavior.
mod run_suites_requirements;
#[path = "routes/run_suites/run_suites.shared.rs"]
/// Provides internal `Run Suites_shared` behavior.
pub(crate) mod run_suites_shared;

#[cfg(test)]
#[path = "routes/runs/runs.lifecycle_openapi_tests.rs"]
/// Verifies documented response statuses for lifecycle Run operations.
mod runs_lifecycle_openapi_tests;
#[path = "api.service_run_suite_registrations.rs"]
/// Registers named `RunSuite` route responsibilities.
mod run_suite_registrations;
pub(crate) use run_suite_registrations::*;
