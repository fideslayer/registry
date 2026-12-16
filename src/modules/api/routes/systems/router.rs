use std::sync::Arc;

use axum::{
    routing::{get, post, put},
    Router,
};

use crate::modules::api::service::{
    create_system, delete_system, get_system, list_system_members, list_systems,
    remove_system_member,
    systems_service::pr_validations::{
        get_not_applicable, get_pr_validation, record_not_applicable,
    },
    systems_service::run_plans::{approve_run_plan, create_run_plan, get_run_plan, list_run_plans},
    systems_service::system_github_repository::{
        get_system_github_repository, link_system_github_repository,
        unlink_system_github_repository,
    },
    update_system, upsert_system_member, AppState,
};

/// Builds every System-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/systems", get(list_systems).post(create_system))
        .route(
            "/systems/{system_id}",
            get(get_system).put(update_system).delete(delete_system),
        )
        .route(
            "/systems/{system_id}/github-repository",
            get(get_system_github_repository)
                .put(link_system_github_repository)
                .delete(unlink_system_github_repository),
        )
        .route(
            "/systems/{system_id}/pr-validations",
            get(get_pr_validation),
        )
        .route(
            "/systems/{system_id}/pr-validations/not-applicable",
            post(record_not_applicable).get(get_not_applicable),
        )
        .route(
            "/systems/{system_id}/plans",
            get(list_run_plans).post(create_run_plan),
        )
        .route("/systems/{system_id}/plans/{plan_id}", get(get_run_plan))
        .route(
            "/systems/{system_id}/plans/{plan_id}/approve",
            post(approve_run_plan),
        )
        .route("/systems/{system_id}/members", get(list_system_members))
        .route(
            "/systems/{system_id}/members/{user_id}",
            put(upsert_system_member).delete(remove_system_member),
        )
}
