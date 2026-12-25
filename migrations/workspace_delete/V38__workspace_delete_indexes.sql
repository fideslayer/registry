-- Indexes for the Workspace delete, which finds dependent rows through JSON subqueries and foreign keys.
-- Refinery runs each migration in its own transaction, and CREATE INDEX CONCURRENTLY cannot run in one.
-- On a database that already holds data, build the four indexes first, outside Refinery, one statement
-- at a time, so the table takes no write lock:
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS flows_system_id_idx ON flows ((data::jsonb ->> 'system_id'));
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS runs_flow_id_idx ON runs (flow_id);
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS run_suites_environment_system_idx ON run_suites ((data::jsonb #>> '{environment,system_id}'));
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS run_suites_flow_ids_idx ON run_suites USING GIN ((data::jsonb -> 'flow_ids'));
-- A failed concurrent build leaves an INVALID index under the same name. IF NOT EXISTS keeps it, so the
-- check below stops this migration. Drop the invalid index with DROP INDEX CONCURRENTLY, then rebuild it.
CREATE INDEX IF NOT EXISTS flows_system_id_idx ON flows ((data::jsonb ->> 'system_id'));
CREATE INDEX IF NOT EXISTS runs_flow_id_idx ON runs (flow_id);
CREATE INDEX IF NOT EXISTS run_suites_environment_system_idx ON run_suites ((data::jsonb #>> '{environment,system_id}'));
CREATE INDEX IF NOT EXISTS run_suites_flow_ids_idx ON run_suites USING GIN ((data::jsonb -> 'flow_ids'));
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_index WHERE NOT indisvalid AND indexrelid IN (
      'flows_system_id_idx'::regclass, 'runs_flow_id_idx'::regclass,
      'run_suites_environment_system_idx'::regclass, 'run_suites_flow_ids_idx'::regclass)) THEN
    RAISE EXCEPTION 'a Workspace delete index is INVALID: drop it and rebuild it with CREATE INDEX CONCURRENTLY';
  END IF;
END $$;
