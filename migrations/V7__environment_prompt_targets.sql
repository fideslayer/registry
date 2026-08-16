-- Environments identify reusable user-facing test targets. Execution placement is platform configuration.
ALTER TABLE environments
    DROP COLUMN IF EXISTS site_url,
    DROP COLUMN IF EXISTS runtime;
