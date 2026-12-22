/// A rejected request is logged, but never with the values that the caller sent.
pub(super) fn assert_no_private(logs: &[u8]) {
    let output = String::from_utf8_lossy(logs);
    let private =
        "private=secret client-supplied-user invalid-token tenant.example.test untrusted_";
    assert!(
        !private.split(' ').any(|value| output.contains(value)),
        "{output}"
    );
}
