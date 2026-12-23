-- Indexes for the Workspace delete, which finds dependent rows through JSON subqueries and foreign keys.
CREATE INDEX IF NOT EXISTS flows_system_id_idx ON flows ((data::jsonb ->> 'system_id'));
CREATE INDEX IF NOT EXISTS runs_flow_id_idx ON runs (flow_id);
CREATE INDEX IF NOT EXISTS run_suites_environment_system_idx ON run_suites ((data::jsonb #>> '{environment,system_id}'));
CREATE INDEX IF NOT EXISTS run_suites_flow_ids_idx ON run_suites USING GIN ((data::jsonb -> 'flow_ids'));
