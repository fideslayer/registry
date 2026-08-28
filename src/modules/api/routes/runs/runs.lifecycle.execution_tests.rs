use super::{ensure_local_agent_handoff, RunExecutionTarget};

#[test]
fn local_agent_handoff_is_allowed_without_starting_managed_runtime() {
    assert!(ensure_local_agent_handoff(RunExecutionTarget::LocalAgent).is_ok());
}

#[test]
fn managed_remote_execution_is_rejected_until_available() {
    let error = ensure_local_agent_handoff(RunExecutionTarget::Remote)
        .expect_err("managed remote execution must remain unavailable");

    assert_eq!(
        error.to_string(),
        "bad request: managed remote execution is not available yet"
    );
}
