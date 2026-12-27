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
)
SELECT origins.subject_name FROM action_origins AS origins
WHERE origins.subject = $2 AND origins.subject_name IS NOT NULL AND (
    (origins.record_type IN ('run', 'run_review') AND origins.record_id IN (
        SELECT runs.id FROM runs
        JOIN flows ON flows.id = runs.flow_id
        JOIN systems ON systems.id::text = flows.data::jsonb ->> 'system_id'
        WHERE systems.workspace_id = (SELECT workspace_id FROM run_workspace)))
    OR (origins.record_type = 'report' AND origins.record_id IN (
        SELECT reports.id FROM reports
        JOIN systems ON systems.id = reports.system_id
        WHERE systems.workspace_id = (SELECT workspace_id FROM run_workspace))))
ORDER BY origins.created_at DESC LIMIT 1";

/// Reads the owner's name from another record of the Run's Workspace, if one was sent.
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
