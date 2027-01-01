use postgres::Client;

use super::service::ApiError;

/// Latest name `subject` sent on a Run, Run review or Report of the Run's Workspace.
/// Names never cross Workspaces; the legacy placeholder Workspace shares none. Soft-deleted rows count.
const OWNER_NAME_SQL: &str = "\
WITH run_workspace AS (
    SELECT systems.workspace_id FROM runs
    JOIN flows ON flows.id = runs.flow_id
    JOIN systems ON systems.id::text = flows.data::jsonb ->> 'system_id'
    WHERE runs.id = $1 AND systems.workspace_id <> 'legacy-unassigned'
), records (record_type, record_id) AS (
    SELECT kinds.record_type, runs.id FROM runs
    JOIN flows ON flows.id = runs.flow_id
    JOIN systems ON systems.id::text = flows.data::jsonb ->> 'system_id'
    CROSS JOIN (VALUES ('run'), ('run_review')) AS kinds (record_type)
    WHERE systems.workspace_id = (SELECT workspace_id FROM run_workspace)
    UNION ALL
    SELECT 'report', reports.id FROM reports
    JOIN systems ON systems.id = reports.system_id
    WHERE systems.workspace_id = (SELECT workspace_id FROM run_workspace)
)
SELECT origins.subject_name FROM records
JOIN action_origins AS origins USING (record_type, record_id)
WHERE origins.subject = $2 AND origins.subject_name IS NOT NULL
ORDER BY origins.created_at DESC LIMIT 1";

/// Reads the owner's name from another record of the Run's Workspace, if one was sent.
// shortcut: `subject` has no index, so the join goes through the (record_type, record_id) key over
// every record of the Workspace. Add a partial index on `subject` when Workspaces grow large.
#[tracing::instrument(name = "db.owner_name_lookup", skip_all, fields(%run_id))]
pub(crate) fn owner_name_in_workspace(
    db: &mut Client,
    run_id: &str,
    subject: &str,
) -> Result<Option<String>, ApiError> {
    db.query_opt(OWNER_NAME_SQL, &[&run_id, &subject])
        .map_err(ApiError::read)?
        .map(|row| row.try_get(0).map_err(ApiError::read))
        .transpose()
}
