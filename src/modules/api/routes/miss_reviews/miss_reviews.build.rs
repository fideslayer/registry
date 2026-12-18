use crate::modules::api::clock::now_rfc3339;
use crate::modules::api::service::miss_cause::MissCause;
use crate::modules::api::service::miss_types::{AffectedRun, CreateMissReviewRequest, MissReport};
use crate::modules::api::service::{ApiError, Flow};

use super::classify::{classify, Facts};
use super::facts::{tagged, GoRun};
use super::offers::offers;

/// Builds the report: finds earlier Go Runs that missed the area, names the causes, offers fixes.
pub(super) fn build(
    system_id: &str,
    request: CreateMissReviewRequest,
    runs: &[GoRun],
    flows: &[Flow],
) -> MissReport {
    let flow_for_kind = flows.iter().any(|flow| tagged(flow, request.area_kind));
    let mut affected = Vec::new();
    let mut since = None;
    for go in runs {
        let run = &go.stored.run;
        let same_target = request.head_sha.is_some() && request.head_sha == go.head_sha
            || request.pr_number.is_some() && request.pr_number == go.pr_number;
        let facts = Facts {
            plan: go.plan.as_ref(),
            same_target,
            flow_for_kind,
            strength: run.evidence_strength.as_deref(),
            has_evidence: run
                .steps
                .iter()
                .flatten()
                .any(|step| !step.evidence.is_empty()),
        };
        let Some(cause) = classify(request.area_kind, &facts) else {
            continue;
        };
        since = Some(run.created_at.clone());
        affected.push(AffectedRun {
            run_id: run.id.clone(),
            pr_number: go.pr_number,
            head_sha: go.head_sha.clone(),
            verdict: "approved".to_string(),
            cause,
        });
    }
    let causes: Vec<MissCause> = affected.iter().map(|run| run.cause).collect();
    let cause = causes.first().copied().unwrap_or(if flow_for_kind {
        MissCause::CheckBlind
    } else {
        MissCause::NoFlow
    });
    MissReport {
        id: uuid::Uuid::new_v4().to_string(),
        system_id: system_id.to_string(),
        area_kind: request.area_kind,
        actions: offers(&[&[cause], causes.as_slice()].concat(), &request.description),
        description: request.description,
        pr_number: request.pr_number,
        head_sha: request.head_sha,
        created_at: now_rfc3339(),
        since,
        cause,
        affected_runs: affected,
    }
}

/// Rejects a blank description, a non-positive PR number and a malformed commit id.
pub(super) fn validate(request: &CreateMissReviewRequest) -> Result<(), ApiError> {
    let bad_sha = request.head_sha.as_deref().is_some_and(|sha| {
        sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    });
    if request.description.trim().is_empty() || request.description.len() > 2000 {
        return Err(ApiError::BadRequest("description needs 1 to 2000 characters".to_string()));
    }
    if request.pr_number.is_some_and(|number| number < 1) || bad_sha {
        return Err(ApiError::BadRequest("pr_number or head_sha is invalid".to_string()));
    }
    Ok(())
}
