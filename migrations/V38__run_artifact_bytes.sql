-- Keep uploaded files in the database: the disk of a Cloud Run instance does not outlive the
-- instance and other instances cannot read it.
ALTER TABLE run_artifacts ADD COLUMN IF NOT EXISTS data BYTEA;
