use std::collections::HashMap;

use crate::modules::api::service::runs_lifecycle_service::runs_plan_build::build_plan;
use crate::modules::api::service::{
    ApiError, ChangeKind, PlanAreaInput, PlanDecision, SetRunPlanRequest,
};

fn area(kind: ChangeKind, files: &[&str], flow: Option<&str>) -> PlanAreaInput {
    PlanAreaInput {
        kind,
        title: "Area".to_string(),
        files: files.iter().map(ToString::to_string).collect(),
        flow_id: flow.map(ToString::to_string),
        artifacts: Vec::new(),
    }
}

fn names() -> HashMap<String, String> {
    HashMap::from([("f1".to_string(), "Gates".to_string())])
}

fn build(areas: Vec<PlanAreaInput>) -> Result<crate::modules::api::service::RunPlan, ApiError> {
    build_plan(SetRunPlanRequest { areas }, &names(), "now")
}

#[test]
fn covered_and_uncovered_areas_get_their_decision_and_flow_name() {
    let plan = build(vec![
        area(ChangeKind::Code, &["a.rs"], Some("f1")),
        area(ChangeKind::Email, &["m.html"], None),
    ])
    .expect("plan builds");
    assert_eq!(plan.areas[0].decision, PlanDecision::Covered);
    assert_eq!(plan.areas[0].flow_name.as_deref(), Some("Gates"));
    assert_eq!(plan.areas[1].decision, PlanDecision::Uncovered);
    assert_eq!(plan.areas[1].id, "area-2");
}

#[test]
fn bad_plans_are_rejected() {
    let cases = [
        vec![],
        vec![area(ChangeKind::Code, &[], None)],
        vec![area(ChangeKind::Code, &["a.rs"], Some("other"))],
        vec![
            area(ChangeKind::Code, &["a.rs"], None),
            area(ChangeKind::Docs, &["a.rs"], None),
        ],
    ];
    for areas in cases {
        assert!(matches!(build(areas), Err(ApiError::BadRequest(_))));
    }
}

#[test]
fn blank_file_name_is_rejected() {
    let error = build(vec![area(ChangeKind::Code, &["  "], None)]).expect_err("blank file");
    assert!(matches!(error, ApiError::BadRequest(text) if text.contains("blank")));
}

#[test]
fn a_covered_ui_area_without_a_visual_artifact_says_what_to_add() {
    let error =
        build(vec![area(ChangeKind::LookUi, &["a.css"], Some("f1"))]).expect_err("no visual");
    assert!(matches!(error, ApiError::BadRequest(text) if text.contains("\"artifacts\"")));
    assert!(build(vec![area(ChangeKind::LookUi, &["a.css"], None)]).is_ok());
    assert!(build(vec![area(ChangeKind::Code, &["a.rs"], Some("f1"))]).is_ok());
}
