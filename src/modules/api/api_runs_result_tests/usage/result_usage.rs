use super::*;

fn reported_usage() -> RunUsage {
    RunUsage {
        tool_calls: Some(37),
        tokens: Some(48_200),
        ..Default::default()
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
fn input_and_output_tokens_round_trip() {
    let request: SubmitRunResultRequest = serde_json::from_value(serde_json::json!({
        "steps": [{ "key": "open", "status": "passed" }],
        "usage": { "tokens_in": 12000, "tokens_out": 3400 }
    }))
    .expect("usage parses");

    let mut run = local_agent_run();
    apply_run_result(&mut run, request).expect("result applies");

    let usage = run.usage.expect("usage is kept");
    assert_eq!(usage.tokens_in, Some(12_000));
    assert_eq!(usage.tokens_out, Some(3_400));
}

#[test]
fn negative_usage_counts_are_rejected() {
    let bad = [
        RunUsage {
            tool_calls: Some(-1),
            ..Default::default()
        },
        RunUsage {
            tokens: Some(-5),
            ..Default::default()
        },
        RunUsage {
            tokens_out: Some(-7),
            ..Default::default()
        },
        RunUsage {
            tokens_in: Some(-3),
            ..Default::default()
        },
    ];
    for usage in bad {
        let mut run = local_agent_run();
        let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
        request.usage = Some(usage);

        let result = apply_run_result(&mut run, request);

        assert!(matches!(result, Err(ApiError::BadRequest(_))));
        assert!(run.steps.is_none());
        assert_eq!(run.usage, None);
    }
}

#[test]
fn empty_usage_is_stored_as_none() {
    let mut run = local_agent_run();
    let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
    request.usage = Some(serde_json::from_value(serde_json::json!({})).expect("usage parses"));

    apply_run_result(&mut run, request).expect("result applies");

    assert_eq!(run.usage, None);
}

#[test]
fn usage_counts_above_the_limit_are_rejected() {
    let over = [
        RunUsage {
            tool_calls: Some(1_000_000_001),
            ..Default::default()
        },
        RunUsage {
            tokens: Some(1_000_000_001),
            ..Default::default()
        },
        RunUsage {
            tokens_in: Some(1_000_000_001),
            ..Default::default()
        },
        RunUsage {
            tokens_out: Some(1_000_000_001),
            ..Default::default()
        },
    ];
    for usage in over {
        let mut run = local_agent_run();
        let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
        request.usage = Some(usage);

        let result = apply_run_result(&mut run, request);

        assert!(matches!(result, Err(ApiError::BadRequest(_))));
        assert!(run.steps.is_none());
        assert_eq!(run.usage, None);
    }
}

#[test]
fn usage_counts_at_the_limit_are_kept() {
    let mut run = local_agent_run();
    let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
    request.usage = Some(RunUsage {
        tool_calls: Some(1_000_000_000),
        tokens: Some(0),
        ..Default::default()
    });

    apply_run_result(&mut run, request).expect("result applies");

    assert_eq!(
        run.usage,
        Some(RunUsage {
            tool_calls: Some(1_000_000_000),
            tokens: Some(0),
            ..Default::default()
        })
    );
}

#[test]
fn run_without_a_usage_key_deserializes_to_none() {
    let mut value = serde_json::to_value(local_agent_run()).expect("run serializes");
    value
        .as_object_mut()
        .expect("run is a JSON object")
        .remove("usage");

    let run: Run = serde_json::from_value(value).expect("run without usage parses");

    assert_eq!(run.usage, None);
}
