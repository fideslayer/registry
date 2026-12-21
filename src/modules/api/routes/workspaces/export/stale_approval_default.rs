/// Default for a System document that omits the stale approval choice.
pub(crate) const fn dismisses_by_default() -> bool {
    true
}

/// Omits the default stale approval choice from the transfer document.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde skip_serializing_if passes &bool")]
pub(crate) const fn is_dismissing(value: &bool) -> bool {
    *value
}
