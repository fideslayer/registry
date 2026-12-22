use super::linked_target;
use crate::modules::api::service::systems_service::system_github_repository::SystemGithubRepository;

#[test]
fn run_naming_another_repository_posts_only_to_the_linked_repository() {
    let link = SystemGithubRepository {
        system_id: "system".to_string(),
        repository_id: "99".to_string(),
        repository: "owner/linked".to_string(),
        pr_gate_enforcement: None,
        approval_scope: None,
    };
    assert_eq!(
        linked_target(&link, "99"),
        Some(("owner/linked".to_string(), 99))
    );
    assert_eq!(linked_target(&link, "100"), None);
}
