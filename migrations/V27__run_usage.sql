-- Usage a local agent self-reports with its Run result. Columns stay NULL when not reported.
ALTER TABLE runs ADD COLUMN IF NOT EXISTS usage_tool_calls BIGINT;
ALTER TABLE runs ADD COLUMN IF NOT EXISTS usage_tokens BIGINT;
