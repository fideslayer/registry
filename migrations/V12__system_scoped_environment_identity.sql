-- Environments are scoped to their owning System. A deployment name such as
-- `staging` may therefore exist under more than one System.
--
-- Existing rows remain valid because the former globally unique `id` becomes
-- the per-System `environment_key`. No relational reference points at that id.
DO $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM information_schema.columns
        WHERE table_schema = 'public'
          AND table_name = 'environments'
          AND column_name = 'id'
    ) THEN
        ALTER TABLE environments RENAME COLUMN id TO environment_key;
    END IF;
END $$;

ALTER TABLE environments
    DROP CONSTRAINT environments_pkey,
    ADD CONSTRAINT environments_pkey PRIMARY KEY (system_id, environment_key);
