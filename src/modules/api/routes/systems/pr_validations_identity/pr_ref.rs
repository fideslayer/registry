/// Reads the pull request number from a `refs/pull/<n>/merge` or `refs/pull/<n>/head` ref.
/// Any other ref gives `None`, including leading zeros and numbers beyond `u64`.
pub(super) fn pr_number_from_ref(git_ref: &str) -> Option<u64> {
    let (number, suffix) = git_ref.strip_prefix("refs/pull/")?.split_once('/')?;
    if suffix != "merge" && suffix != "head" {
        return None;
    }
    let well_formed = number.bytes().all(|byte| byte.is_ascii_digit()) && !number.starts_with('0');
    if !well_formed {
        return None;
    }
    number.parse().ok()
}
