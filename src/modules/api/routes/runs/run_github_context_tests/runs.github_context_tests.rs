use super::*;

/// Builds a GitHub context with valid defaults for each test to override.
fn context(repository_id: &str, pr_number: u64, head_sha: &str) -> RunGithubContext {
    RunGithubContext {
        repository_id: repository_id.to_string(),
        repository: "owner/name".to_string(),
        pr_number,
        head_sha: head_sha.to_string(),
        pr_title: None,
    }
}

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn accepts_well_formed_github_context() {
    assert!(context("123", 7, SHA).validate().is_ok());
}

#[test]
fn rejects_malformed_head_sha() {
    assert!(context("123", 7, &SHA.to_uppercase()).validate().is_err());
    let short = "123456789abcdef0123456789abcdef01234567";
    assert!(context("123", 7, short).validate().is_err());
    assert!(
        context("123", 7, "g123456789abcdef0123456789abcdef01234567")
            .validate()
            .is_err()
    );
}

#[test]
fn rejects_invalid_pr_number_and_repository_id() {
    assert!(context("123", 0, SHA).validate().is_err());
    assert!(context("0123", 7, SHA).validate().is_err());
}

#[test]
fn rejects_blank_or_control_character_pr_title() {
    let mut github = context("123", 7, SHA);
    for title in ["", "   ", "\t\n", "feat: a\u{0000}b", "feat:\nnext line"] {
        github.pr_title = Some(title.to_string());
        assert!(
            github.validate().is_err(),
            "title {title:?} should be rejected"
        );
    }
    github.pr_title = Some("feat: keep the title".to_string());
    assert!(github.validate().is_ok());
}

#[test]
fn rejects_overlong_pr_title() {
    let mut github = context("123", 7, SHA);
    github.pr_title = Some("t".repeat(256));
    assert!(github.validate().is_ok());
    github.pr_title = Some("t".repeat(257));
    assert!(github.validate().is_err());
}
