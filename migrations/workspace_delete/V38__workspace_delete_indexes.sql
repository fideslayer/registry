-- Indexes for the Workspace delete, which finds dependent rows through JSON subqueries and foreign keys.
-- Refinery runs each migration in its own transaction, and CREATE INDEX CONCURRENTLY cannot run in one.
-- On a database that already holds data, build the four indexes first, outside Refinery, one statement
-- at a time, so the table takes no write lock:
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS flows_system_id_idx ON flows ((data::jsonb ->> 'system_id'));
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS runs_flow_id_idx ON runs (flow_id);
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS run_suites_environment_system_idx ON run_suites ((data::jsonb #>> '{environment,system_id}'));
--   CREATE INDEX CONCURRENTLY IF NOT EXISTS run_suites_flow_ids_idx ON run_suites USING GIN ((data::jsonb -> 'flow_ids'));
-- A failed concurrent build leaves an INVALID index under the same name. This migration refuses it, so drop it
-- with DROP INDEX CONCURRENTLY and rebuild it. On an empty database the plain builds below take no real lock.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_index i JOIN pg_class c ON c.oid = i.indexrelid
             WHERE NOT i.indisvalid AND c.relname IN ('flows_system_id_idx', 'runs_flow_id_idx',
               'run_suites_environment_system_idx', 'run_suites_flow_ids_idx')) THEN
    RAISE EXCEPTION 'a Workspace delete index is INVALID: drop it with DROP INDEX CONCURRENTLY and rebuild it';
  END IF;
  IF (EXISTS (SELECT 1 FROM flows) OR EXISTS (SELECT 1 FROM runs) OR EXISTS (SELECT 1 FROM run_suites))
     AND (SELECT COUNT(*) FROM pg_indexes WHERE indexname IN ('flows_system_id_idx', 'runs_flow_id_idx',
       'run_suites_environment_system_idx', 'run_suites_flow_ids_idx')) < 4 THEN
    RAISE EXCEPTION 'the Workspace delete indexes are missing on a populated database: build them with CREATE INDEX CONCURRENTLY first, see the V38 header';
  END IF;
END $$;
CREATE INDEX IF NOT EXISTS flows_system_id_idx ON flows ((data::jsonb ->> 'system_id'));
CREATE INDEX IF NOT EXISTS runs_flow_id_idx ON runs (flow_id);
CREATE INDEX IF NOT EXISTS run_suites_environment_system_idx ON run_suites ((data::jsonb #>> '{environment,system_id}'));
CREATE INDEX IF NOT EXISTS run_suites_flow_ids_idx ON run_suites USING GIN ((data::jsonb -> 'flow_ids'));
