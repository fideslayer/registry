//! Enforces the `evidence_rule` that a user applied to a System from a miss review.
use crate::modules::api::service::{load_flow, ApiError};

/// The area kind of an applied `evidence_rule` that covers the Flow, if any. A rule covers the
/// Flows of its System that carry the area kind as a tag. Rows are keyed by System and area kind.
pub(crate) fn rule_covering(
    db: &mut postgres::Client,
    flow_id: &str,
) -> Result<Option<String>, ApiError> {
    let Some(flow) = load_flow(db, flow_id)? else {
        return Ok(None);
    };
    let Some(system_id) = flow.system_id.as_deref() else {
        return Ok(None);
    };
    let tags = serde_json::to_value(&flow.tags)?;
    let tags = tags.as_array().cloned().unwrap_or_default();
    let rows = db.query(
        "SELECT area_kind FROM system_rules WHERE system_id = $1 AND rule_kind = 'evidence_rule'",
        &[&system_id],
    ).map_err(ApiError::read)?;
    Ok(rows
        .iter()
        .map(|row| row.get::<_, String>(0))
        .find(|kind| tags.iter().any(|tag| tag.as_str() == Some(kind.as_str()))))
}

/// The refusal for a Run that does not meet the System's rule.
pub(crate) fn refusal(kind: &str) -> ApiError {
    ApiError::Conflict(format!(
        "System rule from a miss review: a `{kind}` Flow needs non-text evidence on every passed step"
    ))
}

#[cfg(test)]
#[path = "runs.evidence_rule_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "runs.evidence_rule_gate_tests.rs"]
mod gate_tests;
