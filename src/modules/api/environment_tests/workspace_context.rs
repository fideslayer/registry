use super::*;

#[test]
fn workspace_environment_prompt_is_first_class_target_context() {
    let settings = EnvironmentSettings {
        environments: vec![environment(
            "qa",
            "Marketing website",
            "Use seeded QA data for signup coverage.",
        )],
    };
    let flow = flow_for_test();
    let run = run_with_environment("qa");

    let task = startup_task(&flow, &run, &settings, &[]);

    assert_eq!(
        task["prompt"],
        "Use seeded QA data for signup coverage.\n\nVerify checkout"
    );
}
