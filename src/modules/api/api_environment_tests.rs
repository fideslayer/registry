use super::*;

#[test]
fn startup_task_uses_selected_environment_initial_prompt() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "prod".to_string(),
        FlowEnvironment {
            initial_prompt: "Run against https://app.x.com using production release-owner data."
                .to_string(),
        },
    );
    environments.insert(
        "staging".to_string(),
        FlowEnvironment {
            initial_prompt: "Run against https://stg.x.com using staging seeded data.".to_string(),
        },
    );
    let flow = Flow {
        environments,
        ..flow_for_test()
    };
    let run = Run {
        environment_key: Some("staging".to_string()),
        ..run_for_test()
    };

    let task = startup_task(&flow, &run);

    assert_eq!(task["environment_key"], "staging");
    assert_eq!(
        task["environment_prompt"],
        "Run against https://stg.x.com using staging seeded data."
    );
    assert_eq!(task["site_url"], "https://stg.x.com");
    assert_eq!(
        task["prompt"],
        "Run against https://stg.x.com using staging seeded data.\n\nVerify checkout"
    );
}
