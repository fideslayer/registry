pub(crate) use super::routes_github_app_check_for_commit::check_body_for;
#[cfg(test)]
pub(crate) use super::routes_github_app_check_for_commit::single_link;

#[cfg(test)]
#[path = "routes.github_app_webhook_target_tests.rs"]
mod tests;
