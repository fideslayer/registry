-- Way back for V38, run by hand with psql once the release that carries V38 is reverted. Refinery never
-- runs this file: its name does not match the V<n>__ pattern. The test in
-- src/modules/api/migration_schema/workspace_delete_indexes.rs runs it, then applies V38 again.
-- DROP INDEX takes a brief ACCESS EXCLUSIVE lock; on a busy database drop each index with
-- DROP INDEX CONCURRENTLY, one statement at a time, and delete the Refinery row last.
DROP INDEX IF EXISTS flows_system_id_idx;
DROP INDEX IF EXISTS runs_flow_id_idx;
DROP INDEX IF EXISTS run_suites_environment_system_idx;
DROP INDEX IF EXISTS run_suites_flow_ids_idx;
DELETE FROM refinery_schema_history WHERE version = 38;
