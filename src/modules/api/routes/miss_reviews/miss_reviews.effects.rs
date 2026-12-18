use serde_json::json;

use crate::modules::api::clock::now_rfc3339;
use crate::modules::api::service::miss_types::MissReport;
use crate::modules::api::service::flows_create_service::flow_for_create_request;
use crate::modules::api::service::{now_iso, save_flow, ApiError, AppState, CreateFlowRequest};

/// Area kind in its wire form, for example `email`.
pub(super) fn area_name(report: &MissReport) -> String {
    serde_json::to_value(report.area_kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Drafts the Flow that an `add_flow` action offers, tagged with the area kind.
pub(super) fn draft_flow(state: &AppState, report: &MissReport) -> Result<String, ApiError> {
    let area = area_name(report);
    let instructions = format!(
        "Check the {area} change the way a real user sees it: {}. Attach a screenshot as evidence.",
        report.description
    );
    let name: String = report.description.chars().take(60).collect();
    let body = json!({"name": name, "instructions": instructions, "tags": [area]});
    let request: CreateFlowRequest = serde_json::from_value(body)?;
    let id = uuid::Uuid::new_v4().to_string();
    let flow = flow_for_create_request(request, report.system_id.clone(), id.clone(), now_iso())?;
    state.with_db(|db| save_flow(db, &flow))?;
    Ok(id)
}

/// Records a plan, evidence or reviewer rule on the System. Applying twice keeps the first row.
pub(super) fn record_rule(
    state: &AppState,
    report: &MissReport,
    rule: &str,
    detail: &str,
) -> Result<(), ApiError> {
    let area = area_name(report);
    state.with_db(|db| {
        db.execute(
            "INSERT INTO system_rules (system_id, rule_kind, area_kind, detail, created_at) \
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
            &[&report.system_id, &rule, &area, &detail, &now_rfc3339()],
        )?;
        Ok(())
    })
}
