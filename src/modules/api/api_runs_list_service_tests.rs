use super::{flow_for_test, run_for_test};
use crate::modules::api::service::runs_list_service::runs_with_systems;

#[test]
fn runs_list_service_excludes_runs_without_a_viewable_system() {
    let mut viewable_run = run_for_test();
    viewable_run.id = "visible-run".to_string();
    let mut hidden_run = run_for_test();
    hidden_run.id = "hidden-run".to_string();
    hidden_run.flow_id = "missing-flow".to_string();

    let runs = runs_with_systems(vec![viewable_run, hidden_run], &[flow_for_test()]);

    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0.id, "visible-run");
    assert_eq!(runs[0].1, "00000000-0000-0000-0000-000000000001");
}
