use postgres::Client;

use crate::modules::api::service::ApiError;

/// The Systems of the Workspace (`$1`), as UUIDs.
const SYSTEMS: &str = "SELECT id FROM systems WHERE workspace_id = $1";
/// The Systems of the Workspace (`$1`), as text, for the tables that keep the id as text.
const SYSTEMS_TEXT: &str = "SELECT id::text FROM systems WHERE workspace_id = $1";
/// The Flows of those Systems; a Flow keeps its System in its JSON. `= ANY` lets `flows_system_id_idx` serve it.
pub(super) const FLOWS: &str = "SELECT id FROM flows WHERE data::jsonb ->> 'system_id' = \
    ANY(ARRAY(SELECT id::text FROM systems WHERE workspace_id = $1))";
/// The Runs of those Flows.
const RUNS: &str = "SELECT id FROM runs WHERE flow_id IN (SELECT id FROM flows WHERE \
    data::jsonb ->> 'system_id' = ANY(ARRAY(SELECT id::text FROM systems WHERE workspace_id = $1)))";
/// The Run Suites whose environment names a System of the Workspace; `run_suites_environment_system_idx` serves it.
pub(super) fn suites_in_systems() -> String {
    format!("SELECT id FROM run_suites WHERE data::jsonb #>> '{{environment,system_id}}' = ANY(ARRAY({SYSTEMS_TEXT}))")
}
/// The Run Suites that list a Flow of the Workspace; the GIN index `run_suites_flow_ids_idx` serves `?|`.
pub(super) fn suites_naming_flows() -> String {
    format!("SELECT id FROM run_suites WHERE (data::jsonb -> 'flow_ids') ?| ARRAY({FLOWS})")
}
/// The Reports of those Systems.
const REPORTS: &str = "SELECT id FROM reports WHERE system_id IN (SELECT id FROM systems WHERE workspace_id = $1)";

/// Deletes every row of one Workspace in one transaction, children before parents, and returns the
/// number of rows removed. Soft-deleted rows go too. It removes nothing when the Workspace has no rows.
///
/// A table that gains a Workspace-owned row must be added here; the test seeds every such table.
pub(crate) fn delete_workspace_rows(db: &mut Client, workspace_id: &str) -> Result<u64, ApiError> {
    let statements = [
        format!(
            "DELETE FROM action_origins WHERE (record_type IN ('run', 'run_review') AND record_id IN ({RUNS})) \
             OR (record_type = 'report' AND record_id IN ({REPORTS}))"
        ),
        format!(
            "DELETE FROM entity_versions WHERE (entity_type = 'flow' AND entity_id IN ({FLOWS})) \
             OR (entity_type = 'report' AND entity_id IN ({REPORTS}))"
        ),
        format!("DELETE FROM run_plans WHERE run_id IN ({RUNS})"),
        format!(
            "DELETE FROM run_suites WHERE id IN ({} UNION {})",
            suites_in_systems(),
            suites_naming_flows()
        ),
        format!("DELETE FROM run_artifacts WHERE run_id IN ({RUNS})"),
        format!("DELETE FROM runs WHERE id IN ({RUNS})"),
        format!("DELETE FROM flow_evidence_requirements WHERE flow_id IN ({FLOWS})"),
        format!("DELETE FROM flows WHERE id IN ({FLOWS})"),
        format!("DELETE FROM reports WHERE id IN ({REPORTS})"),
        format!("DELETE FROM environments WHERE system_id IN ({SYSTEMS})"),
        format!("DELETE FROM system_members WHERE system_id IN ({SYSTEMS})"),
        format!("DELETE FROM system_github_repositories WHERE system_id IN ({SYSTEMS})"),
        format!("DELETE FROM miss_reports WHERE system_id IN ({SYSTEMS_TEXT})"),
        format!("DELETE FROM system_rules WHERE system_id IN ({SYSTEMS_TEXT})"),
        format!("DELETE FROM pr_not_applicable_records WHERE system_id IN ({SYSTEMS_TEXT})"),
        "DELETE FROM workspace_import_plans WHERE workspace_id = $1".to_string(),
        "DELETE FROM shared_environments WHERE workspace_id = $1".to_string(),
        "DELETE FROM workspace_validation_settings WHERE workspace_id = $1".to_string(),
        "DELETE FROM systems WHERE workspace_id = $1".to_string(),
    ];
    let mut transaction = db.transaction()?;
    let mut removed = 0;
    for statement in &statements {
        removed += transaction.execute(statement.as_str(), &[&workspace_id])?;
    }
    transaction.commit()?;
    Ok(removed)
}
