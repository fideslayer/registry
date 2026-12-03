use super::pr_ref::pr_number_from_ref;

#[test]
fn reads_number_from_merge_and_head_refs() {
    assert_eq!(pr_number_from_ref("refs/pull/123/merge"), Some(123));
    assert_eq!(pr_number_from_ref("refs/pull/7/head"), Some(7));
}

#[test]
fn rejects_branch_and_tag_refs() {
    assert_eq!(pr_number_from_ref("refs/heads/main"), None);
    assert_eq!(pr_number_from_ref("refs/tags/v1.0.0"), None);
    assert_eq!(pr_number_from_ref("refs/heads/pull/7/merge"), None);
}

#[test]
fn rejects_non_digits_empty_and_extra_segments() {
    for git_ref in [
        "",
        "refs/pull//merge",
        "refs/pull/x/merge",
        "refs/pull/7a/merge",
        "refs/pull/-1/merge",
        "refs/pull/7/merge/extra",
        "refs/pull/7/open",
        "refs/pull/7",
    ] {
        assert_eq!(pr_number_from_ref(git_ref), None, "{git_ref}");
    }
}

#[test]
fn rejects_leading_zeros_zero_and_overflow() {
    assert_eq!(pr_number_from_ref("refs/pull/007/merge"), None);
    assert_eq!(pr_number_from_ref("refs/pull/0/merge"), None);
    assert_eq!(
        pr_number_from_ref("refs/pull/18446744073709551616/merge"),
        None
    );
    assert_eq!(
        pr_number_from_ref("refs/pull/18446744073709551615/merge"),
        Some(u64::MAX)
    );
}
