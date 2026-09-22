use super::{flow_for_test, run_for_test, runs_with_systems, two_system_fixture};

#[test]
fn runs_list_service_applies_system_id_filter_alone() {
    let (checkout_run, billing_run, flows) = two_system_fixture();

    let runs = runs_with_systems(
        vec![checkout_run, billing_run],
        &flows,
        Some("system-checkout"),
        None,
    );

    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0.id, "run-checkout");
}

#[test]
fn runs_list_service_applies_flow_id_filter_alone() {
    let (checkout_run, billing_run, flows) = two_system_fixture();

    let runs = runs_with_systems(
        vec![checkout_run, billing_run],
        &flows,
        None,
        Some("flow-billing"),
    );

    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0.id, "run-billing");
}

#[test]
fn runs_list_service_applies_matching_system_and_flow_filters_conjunctively() {
    let (checkout_run, billing_run, flows) = two_system_fixture();

    let runs = runs_with_systems(
        vec![checkout_run, billing_run],
        &flows,
        Some("system-checkout"),
        Some("flow-checkout"),
    );

    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0.id, "run-checkout");
}

#[test]
fn runs_list_service_returns_nothing_when_system_and_flow_filters_mismatch() {
    let (checkout_run, billing_run, flows) = two_system_fixture();

    let runs = runs_with_systems(
        vec![checkout_run, billing_run],
        &flows,
        Some("system-checkout"),
        Some("flow-billing"),
    );

    assert!(runs.is_empty());
}

#[test]
fn runs_list_service_returns_nothing_for_an_unmatched_system_id() {
    let (checkout_run, billing_run, flows) = two_system_fixture();

    let runs = runs_with_systems(
        vec![checkout_run, billing_run],
        &flows,
        Some("system-does-not-exist"),
        None,
    );

    assert!(runs.is_empty());
}

#[test]
fn runs_list_service_excludes_orphan_runs_even_when_filters_are_supplied() {
    let mut orphan_run = run_for_test();
    orphan_run.id = "orphan-run".to_string();
    orphan_run.flow_id = "missing-flow".to_string();

    let runs = runs_with_systems(
        vec![orphan_run],
        &[flow_for_test()],
        Some("00000000-0000-0000-0000-000000000001"),
        None,
    );

    assert!(runs.is_empty());
}
