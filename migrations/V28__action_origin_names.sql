-- Display names from the signed gateway context. Null for origins written before names were sent.
ALTER TABLE action_origins ADD COLUMN IF NOT EXISTS subject_name TEXT;
ALTER TABLE action_origins ADD COLUMN IF NOT EXISTS client_name TEXT;
