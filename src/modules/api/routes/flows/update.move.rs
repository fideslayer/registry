//! Moves a Flow to another System of the same workspace. The Flow keeps its id, so its Runs,
//! Run Suites, versions and evidence requirements stay with it.
use axum::http::HeaderMap;

use super::{load_flow, require_system_action, save_flow, ApiError, AppState, Flow};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id,
    systems_service::load_system,
};

/// Finds an unfinished Run of the Flow with an Environment of the System. A Blocked Run is
/// finished: it is terminal, as in the run progress, and no path sets it back to Ready.
const UNFINISHED_RUN: &str = "SELECT id FROM runs WHERE flow_id = $1 AND deleted_at IS NULL \
     AND data::jsonb ->> 'status' IN ('ready', 'initializing', 'running') \
     AND data::jsonb #>> '{environment,system_id}' = $2 ORDER BY created_at LIMIT 1";
/// Finds another Flow of the System with the same name, ignoring case.
const SAME_NAME: &str = "SELECT id, BTRIM(data::jsonb ->> 'name') FROM flows WHERE id <> $1 \
     AND data::jsonb ->> 'system_id' = $2 AND LOWER(BTRIM(data::jsonb ->> 'name')) = LOWER($3) LIMIT 1";
/// Finds an evidence rule of the first System that covers one of the tags and that the second System lacks.
const LOST_RULE: &str = "SELECT area_kind FROM system_rules AS source \
     WHERE system_id = $1 AND rule_kind = 'evidence_rule' AND area_kind = ANY($3) \
     AND NOT EXISTS (SELECT 1 FROM system_rules AS target WHERE target.system_id = $2 \
     AND target.rule_kind = source.rule_kind AND target.area_kind = source.area_kind) LIMIT 1";

/// Sets the requested System on the Flow after authorization on both Systems.
/// Changes nothing when the request names no System or the present one.
pub(super) async fn authorize_move(
    state: &AppState,
    headers: &HeaderMap,
    flow: &mut Flow,
    target: Option<&str>,
) -> Result<(), ApiError> {
    let Some(target) = target.map(normalized_system_id).transpose()? else {
        return Ok(());
    };
    let source = flow.system_id.clone().ok_or(ApiError::NotFound)?;
    if target == source {
        return Ok(());
    }
    let mut workspaces = Vec::new();
    for system_id in [&source, &target] {
        // A deleted System gives no permission, so a Flow cannot move into it.
        require_system_action(state, headers, system_id, SystemAction::EditSystem).await?;
        let system = load_system(state, system_id)?.ok_or(ApiError::NotFound)?;
        workspaces.push(system.workspace_id);
    }
    if workspaces.first() != workspaces.last() {
        return Err(ApiError::BadRequest(
            "a flow can move only to a System of the same workspace".into(),
        ));
    }
    flow.system_id = Some(target);
    Ok(())
}

/// Saves an updated Flow that the caller read in the `source` System, in one transaction.
pub(super) fn save_update(
    db: &mut postgres::Client,
    source: &str,
    flow: &Flow,
) -> Result<(), ApiError> {
    db.batch_execute("BEGIN")?;
    if let Err(error) = check_and_save(db, source, flow) {
        // The first error wins; a failed rollback status does not replace it.
        let _rollback_status = db.batch_execute("ROLLBACK");
        return Err(error);
    }
    db.batch_execute("COMMIT")?;
    Ok(())
}

/// Locks the Flow, checks the move and saves. A new Run also locks the Flow, so it waits for the
/// commit and then sees the new System.
fn check_and_save(db: &mut postgres::Client, source: &str, flow: &Flow) -> Result<(), ApiError> {
    db.query_opt("SELECT 1 FROM flows WHERE id = $1 FOR UPDATE", &[&flow.id])?;
    let stored = load_flow(db, &flow.id)?.ok_or(ApiError::NotFound)?;
    if stored.system_id.as_deref() != Some(source) {
        return Err(ApiError::Conflict(
            "another request moved the flow; load the flow again".into(),
        ));
    }
    let target = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    if target != source {
        refuse_conflicts(db, source, target, flow)?;
    }
    save_flow(db, flow)
}

/// Refuses a move that leaves a wrong reference or removes a rule, and names the exact cause.
fn refuse_conflicts(
    db: &mut postgres::Client,
    source: &str,
    target: &str,
    flow: &Flow,
) -> Result<(), ApiError> {
    if let Some(row) = db.query_opt(UNFINISHED_RUN, &[&flow.id, &source])? {
        let run: String = row.get(0);
        return Err(ApiError::Conflict(format!(
            "run {run} is not finished and uses an environment of the present System; finish, stop or delete the run first"
        )));
    }
    let name = flow.name.trim();
    if let Some(row) = db.query_opt(SAME_NAME, &[&flow.id, &target, &name])? {
        let other: String = row.get(0);
        let other_name: String = row.get(1);
        return Err(ApiError::Conflict(format!(
            "the target System already has a flow named '{other_name}' ({other}); send another name in the same request"
        )));
    }
    let tags: Vec<String> = serde_json::from_value(serde_json::to_value(&flow.tags)?)?;
    if let Some(row) = db.query_opt(LOST_RULE, &[&source, &target, &tags])? {
        let kind: String = row.get(0);
        return Err(ApiError::Conflict(format!(
            "the evidence rule '{kind}' of the present System covers this flow, and the target System has no such rule"
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "update.move_tests.rs"]
mod tests;
