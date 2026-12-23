use super::custom::{add, AddMissActionRequest};
use super::{apply::apply, build::build, facts, store};
use crate::modules::api::service::miss_cause::{ImprovementKind, ImprovementState};
use crate::modules::api::service::miss_types::CreateMissReviewRequest;
use crate::modules::api::service::{ApiError, ChangeKind};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SYSTEM_ID};

fn request(title: &str, detail: &str) -> AddMissActionRequest {
    AddMissActionRequest {
        kind: ImprovementKind::EvidenceRule,
        title: title.to_string(),
        detail: detail.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn custom_actions_get_unique_ids_reject_blanks_and_apply() {
    let (state, _) = fixture().await;
    let (runs, flows) = facts::load(&state, SYSTEM_ID).unwrap();
    let create = CreateMissReviewRequest {
        area_kind: ChangeKind::Email,
        description: "Gmail auto-links".to_string(),
        pr_number: None,
        head_sha: None,
    };
    let report = build(SYSTEM_ID, create, &runs, &flows);
    store::save(&state, &report).unwrap();
    let first = add(&state, SYSTEM_ID, &report.id, &request("Screenshot", "Need one")).unwrap();
    let second = add(&state, SYSTEM_ID, &report.id, &request("Log", "Need a log")).unwrap();
    let ids: Vec<&str> = second.actions.iter().map(|action| action.id.as_str()).collect();
    assert_eq!(&ids[ids.len() - 2..], ["custom-1", "custom-2"]);
    assert_eq!(first.actions.last().unwrap().state, ImprovementState::Offered);
    let blank = add(&state, SYSTEM_ID, &report.id, &request(" ", "x"));
    assert!(matches!(blank, Err(ApiError::BadRequest(_))));
    let applied = apply(&state, SYSTEM_ID, &report.id, "custom-1").unwrap();
    assert_eq!(applied.actions.iter().find(|action| action.id == "custom-1").unwrap().state, ImprovementState::Applied);
}
