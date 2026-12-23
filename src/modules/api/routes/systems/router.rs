use std::sync::Arc;

use axum::{
    routing::{get, post, put},
    Router,
};

use crate::modules::api::service::{
    create_system, delete_system, get_system, list_system_members, list_systems,
    miss_reviews_service::apply::apply_miss_action,
    miss_reviews_service::custom::add_miss_action,
    miss_reviews_service::rerun::rerun_miss_review,
    miss_reviews_service::{create_miss_review, get_miss_review, list_miss_reviews},
    remove_system_member,
    systems_service::pr_validations::{
        get_not_applicable, get_pr_validation, record_not_applicable, start_missing_runs,
    },
    systems_service::system_github_repository::{
        delete_system_github_repository, get_system_github_repository,
        link_system_github_repository, list_repository_systems, list_system_github_repositories,
        lookup_system_github_repository, put_system_github_repository,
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
            "/systems/{system_id}/github-repositories",
            get(list_system_github_repositories),
        )
        .route(
            "/systems/{system_id}/github-repositories/{repository_id}",
            put(put_system_github_repository).delete(delete_system_github_repository),
        )
        .route(
            "/github-repositories/{repository_id}/systems",
            get(list_repository_systems),
        )
        .route(
            "/systems/{system_id}/github-repository/lookup",
            get(lookup_system_github_repository),
        )
        .route(
            "/systems/{system_id}/pr-validations",
            get(get_pr_validation),
        )
        .route(
            "/systems/{system_id}/pr-validations/missing-runs",
            post(start_missing_runs),
        )
        .route(
            "/systems/{system_id}/pr-validations/not-applicable",
            post(record_not_applicable).get(get_not_applicable),
        )
        .route(
            "/systems/{system_id}/miss-reviews",
            post(create_miss_review).get(list_miss_reviews),
        )
        .route(
            "/systems/{system_id}/miss-reviews/{miss_id}",
            get(get_miss_review),
        )
        .route(
            "/systems/{system_id}/miss-reviews/{miss_id}/actions",
            post(add_miss_action),
        )
        .route(
            "/systems/{system_id}/miss-reviews/{miss_id}/actions/{action_id}/apply",
            post(apply_miss_action),
        )
        .route(
            "/systems/{system_id}/miss-reviews/{miss_id}/rerun",
            post(rerun_miss_review),
        )
        .route("/systems/{system_id}/members", get(list_system_members))
        .route(
            "/systems/{system_id}/members/{user_id}",
            put(upsert_system_member).delete(remove_system_member),
        )
}
