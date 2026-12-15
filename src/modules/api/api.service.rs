#![allow(clippy::pub_use, reason = "service module exports API entry types")]
include!("api.service_route_foundations.rs");
include!("api.service_domain_registrations.rs");
#[path = "routes/runs/runs.query.rs"]
/// Provides typed contracts for Run listing query filters.
pub(crate) mod runs_query;
pub(crate) use run_suite_registrations::*;
#[path = "api.service_evidence_type_registrations.rs"]
/// Registers named evidence response-contract responsibilities.
mod evidence_type_registrations;
include!("api.service_workspace_registrations.rs");
#[path = "routes/routes.github_app_auth.rs"]
/// Reads GitHub App settings and signs its JWT.
pub(crate) mod github_app_auth;
#[path = "routes/routes.github_app_check_body.rs"]
/// Maps verdicts to check-run bodies.
pub(crate) mod github_app_check_body;
#[path = "routes/routes.github_app_check_key.rs"]
/// Reads the repository id and head sha of a Run, before its check post lock.
pub(crate) mod github_app_check_key;
#[path = "routes/routes.github_app_check_lock.rs"]
/// Serializes check posts per repository id and head sha.
pub(crate) mod github_app_check_lock;
#[path = "routes/routes.github_app_check_span.rs"]
/// Creates and records the span of a Run check publish.
pub(crate) mod github_app_check_span;
#[path = "routes/routes.github_app_check_text.rs"]
/// Words the check output for people and for agents.
pub(crate) mod github_app_check_text;
#[path = "routes/routes.github_app_checks.rs"]
/// Publishes the `FidesLayer` `validation` check run through the GitHub App.
pub(crate) mod github_app_checks;
#[path = "routes/routes.github_app_config_warning.rs"]
/// Warns at startup when the GitHub App config is half set.
pub mod github_app_config_warning;
#[path = "routes/routes.github_app_error.rs"]
/// Keeps the HTTP status of a failed GitHub App call.
pub(crate) mod github_app_error;
#[path = "routes/routes.github_app_head_failure.rs"]
/// Classifies and reports failed pull request head lookups.
pub(crate) mod github_app_head_failure;
#[path = "routes/routes.github_app_http.rs"]
/// Sends the GitHub App REST calls that create a check run.
pub(crate) mod github_app_http;
#[path = "routes/routes.github_app_pending_check.rs"]
/// Finds the verdict and System repository link that a check run publishes.
pub(crate) mod github_app_pending_check;
#[path = "routes/routes.github_app_pull_head.rs"]
/// Reads a pull request head commit through the GitHub App.
pub(crate) mod github_app_pull_head;
#[path = "routes/routes.github_app_token.rs"]
/// Mints GitHub App installation tokens scoped to one repository.
pub(crate) mod github_app_token;
#[path = "routes/routes.github_app_webhook.rs"]
/// Receives GitHub pull request webhooks and answers the delivery.
pub(crate) mod github_app_webhook;
#[path = "routes/routes.github_app_webhook_commit.rs"]
/// Reads the typed commit target of a pull request webhook event.
pub(crate) mod github_app_webhook_commit;
#[path = "routes/routes.github_app_webhook_delivery.rs"]
/// Reads the event name and pull request commit of a webhook delivery.
pub(crate) mod github_app_webhook_delivery;
#[path = "routes/routes.github_app_webhook_fallback.rs"]
/// Reads the four fields of a pull request delivery that the typed parse rejects.
pub(crate) mod github_app_webhook_fallback;
#[path = "routes/routes.github_app_webhook_in_flight.rs"]
/// Limits webhook checks in flight and counts the ones dropped.
pub(crate) mod github_app_webhook_in_flight;
#[path = "routes/routes.github_app_webhook_publish.rs"]
/// Posts the webhook check in the background under the publish lock.
pub(crate) mod github_app_webhook_publish;
#[path = "routes/routes.github_app_webhook_receive.rs"]
/// Answers one webhook delivery after its signature is checked.
pub(crate) mod github_app_webhook_receive;
#[path = "routes/routes.github_app_webhook_signature.rs"]
/// Verifies the GitHub webhook signature over the raw body.
pub(crate) mod github_app_webhook_signature;
#[path = "routes/routes.github_app_webhook_target.rs"]
/// Decides the check for one pull request commit from the linked System.
pub(crate) mod github_app_webhook_target;
#[path = "routes/routes.github_app_check_for_commit.rs"]
/// Builds the check body for one commit of a linked repository.
mod routes_github_app_check_for_commit;
#[path = "routes/routes.github_app_lookup_body.rs"]
/// Builds the check body from a commit verdict lookup.
mod routes_github_app_lookup_body;
#[path = "routes/routes.github_app_run_context.rs"]
/// Reads the System and GitHub head of a Run for its check.
mod routes_github_app_run_context;
#[cfg(test)]
#[path = "routes/runs/runs.lifecycle_openapi_tests.rs"]
/// Verifies documented response statuses for lifecycle Run operations.
mod runs_lifecycle_openapi_tests;
#[cfg(test)]
#[path = "routes/runs/runs.list_openapi_tests.rs"]
/// Verifies documented optional query filters for the Run listing operation.
mod runs_list_openapi_tests;
