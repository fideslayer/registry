use crate::modules::api::action_origin_actor_read::RecordActor;
use crate::modules::api::run_response::RunActorFields;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::agent_may_approve;
use crate::modules::api::service::{PlanDecision, Run};

fn run_with(strength: Option<&str>) -> Run {
    serde_json::from_value(serde_json::json!({
        "id": "run-1", "flow_id": "flow-1", "status": "done", "confidence": null,
        "agent_summary": null, "report": null, "blocked_bucket": null, "review_decision": null,
        "reviewer_kind": null, "review_note": null, "created_at": "2026-12-17T00:00:00Z",
        "finished_at": null, "reviewed_at": null, "archived_at": null, "usage": null,
        "evidence_strength": strength,
    }))
    .expect("run parses")
}

#[test]
fn an_agent_may_approve_only_complete_coverage_with_evidence() {
    let mut plan = super::plan_test_support::one_area_plan();
    assert!(agent_may_approve(&plan, &run_with(Some("standard"))));
    assert!(agent_may_approve(&plan, &run_with(Some("strong"))));
    assert!(!agent_may_approve(&plan, &run_with(Some("weaker"))));
    assert!(!agent_may_approve(&plan, &run_with(Some("none"))));
    assert!(!agent_may_approve(&plan, &run_with(None)));
    plan.areas[0].decision = PlanDecision::NotApplicable;
    assert!(agent_may_approve(&plan, &run_with(Some("standard"))));
    plan.areas[0].decision = PlanDecision::Uncovered;
    assert!(!agent_may_approve(&plan, &run_with(Some("strong"))));
}

fn actor(via: &'static str, name: Option<&str>) -> RecordActor {
    RecordActor {
        subject: "owner-1".to_string(),
        via: Some(via),
        display_name: None,
        subject_name: name.map(str::to_string),
    }
}

#[test]
fn an_agent_review_names_the_owner_and_flags_self_approval() {
    let fields = RunActorFields::new((
        Some(actor("agent", None)),
        Some(actor("agent", Some("Ofek"))),
    ));
    assert_eq!(fields.on_behalf_of.as_deref(), Some("owner-1"));
    assert_eq!(fields.on_behalf_of_name.as_deref(), Some("Ofek"));
    assert!(fields.self_approved);
}

#[test]
fn a_person_review_has_no_principal_and_is_not_self_approval() {
    let fields = RunActorFields::new((
        Some(actor("agent", None)),
        Some(actor("person", Some("Ofek"))),
    ));
    assert_eq!(fields.on_behalf_of, None);
    assert!(!fields.self_approved);
}

#[test]
fn only_a_session_credential_proves_a_person_reviewer() {
    use crate::modules::api::action_origin::WriteOrigin;
    use crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::reviewer_of;
    use crate::modules::api::service::ReviewerKind;
    let origin = |credential_type: &str| WriteOrigin {
        credential_type: credential_type.to_string(),
        ..WriteOrigin::unknown()
    };
    assert_eq!(reviewer_of(&origin("session")), ReviewerKind::Human);
    for other in ["mcp_oauth", "api_token", "unknown"] {
        assert_eq!(reviewer_of(&origin(other)), ReviewerKind::Agent, "{other}");
    }
}
