use super::*;

fn reported_usage() -> RunUsage {
    RunUsage {
        tool_calls: Some(37),
        tokens: Some(48_200),
    }
}

#[test]
fn usage_is_optional_on_submit() {
    let with: SubmitRunResultRequest = serde_json::from_value(serde_json::json!({
        "steps": [],
        "usage": { "tool_calls": 37, "tokens": 48200 }
    }))
    .expect("usage parses");
    let without: SubmitRunResultRequest =
        serde_json::from_value(serde_json::json!({ "steps": [] })).expect("old client parses");

    assert_eq!(with.usage, Some(reported_usage()));
    assert_eq!(without.usage, None);
}

#[test]
fn applied_result_keeps_usage() {
    let mut run = local_agent_run();
    let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
    request.usage = Some(reported_usage());

    apply_run_result(&mut run, request).expect("result applies");

    assert_eq!(run.usage, Some(reported_usage()));
}

#[test]
fn negative_usage_counts_are_rejected() {
    let bad = [
        RunUsage {
            tool_calls: Some(-1),
            tokens: None,
        },
        RunUsage {
            tool_calls: None,
            tokens: Some(-5),
        },
    ];
    for usage in bad {
        let mut run = local_agent_run();
        let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
        request.usage = Some(usage);

        let result = apply_run_result(&mut run, request);

        assert!(matches!(result, Err(ApiError::BadRequest(_))));
        assert!(run.steps.is_none());
    }
}
