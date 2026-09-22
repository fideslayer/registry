use super::{flow_for_test, run_for_test};
use crate::modules::api::service::runs_list_service::runs_with_systems;

#[path = "api_runs_list_service_filter_tests.rs"]
mod filter_tests;

#[test]
fn runs_list_service_excludes_runs_without_a_viewable_system() {
    let mut viewable_run = run_for_test();
    viewable_run.id = "visible-run".to_string();
    let mut hidden_run = run_for_test();
    hidden_run.id = "hidden-run".to_string();
    hidden_run.flow_id = "missing-flow".to_string();

    let runs = runs_with_systems(
        vec![viewable_run, hidden_run],
        &[flow_for_test()],
        None,
        None,
    );

    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0.id, "visible-run");
    assert_eq!(runs[0].1, "00000000-0000-0000-0000-000000000001");
}

pub(super) fn two_system_fixture() -> (
    crate::modules::api::service::Run,
    crate::modules::api::service::Run,
    Vec<crate::modules::api::service::Flow>,
) {
    let mut checkout_flow = flow_for_test();
    checkout_flow.id = "flow-checkout".to_string();
    checkout_flow.system_id = Some("system-checkout".to_string());

    let mut billing_flow = flow_for_test();
    billing_flow.id = "flow-billing".to_string();
    billing_flow.system_id = Some("system-billing".to_string());

    let mut checkout_run = run_for_test();
    checkout_run.id = "run-checkout".to_string();
    checkout_run.flow_id = "flow-checkout".to_string();

    let mut billing_run = run_for_test();
    billing_run.id = "run-billing".to_string();
    billing_run.flow_id = "flow-billing".to_string();

    (checkout_run, billing_run, vec![checkout_flow, billing_flow])
}

#[test]
fn runs_list_service_returns_every_viewable_run_when_unfiltered() {
    let (checkout_run, billing_run, flows) = two_system_fixture();

    let runs = runs_with_systems(vec![checkout_run, billing_run], &flows, None, None);

    assert_eq!(runs.len(), 2);
}
