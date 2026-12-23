use super::{ApiError, EvidenceKind, EvidenceRequirement};

/// Returns the stored text of a kind: the snake case name serde uses.
fn kind_text(kind: EvidenceKind) -> Result<String, ApiError> {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .ok_or_else(|| ApiError::BadRequest("unknown evidence kind".to_string()))
}

/// Loads the evidence a Flow requires, ordered by step key.
pub(crate) fn load_requirements(
    db: &mut postgres::Client,
    flow_id: &str,
) -> Result<Vec<EvidenceRequirement>, ApiError> {
    let rows = db.query(
        "SELECT step_key, kind FROM flow_evidence_requirements \
         WHERE flow_id = $1 ORDER BY step_key, kind",
        &[&flow_id],
    ).map_err(ApiError::read)?;
    rows.iter()
        .map(|row| {
            let kind: String = row.get(1);
            Ok(EvidenceRequirement {
                step_key: row.get(0),
                kind: serde_json::from_value(serde_json::Value::String(kind))
                    .map_err(|_unknown| ApiError::BadRequest("unknown evidence kind".to_string()))?,
            })
        })
        .collect()
}

/// Replaces the evidence a Flow requires in one transaction.
pub(crate) fn replace_requirements(
    db: &mut postgres::Client,
    flow_id: &str,
    requirements: &[EvidenceRequirement],
) -> Result<(), ApiError> {
    let mut tx = db.transaction()?;
    tx.execute("DELETE FROM flow_evidence_requirements WHERE flow_id = $1", &[&flow_id])?;
    for requirement in requirements {
        tx.execute(
            "INSERT INTO flow_evidence_requirements (flow_id, step_key, kind) \
             VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            &[&flow_id, &requirement.step_key, &kind_text(requirement.kind)?],
        )?;
    }
    tx.commit()?;
    Ok(())
}
