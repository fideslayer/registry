use super::RunExecutionTarget;

#[test]
fn remote_execution_target_remains_a_supported_api_value() {
    assert_eq!(
        serde_json::to_value(RunExecutionTarget::Remote).expect("serialize remote target"),
        serde_json::json!("remote")
    );
}
