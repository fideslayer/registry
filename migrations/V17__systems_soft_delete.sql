-- Preserve System identity and dependent Report audit records after deletion.
ALTER TABLE systems ADD COLUMN deleted_at TEXT;

DROP INDEX systems_workspace_id_name_key;
CREATE UNIQUE INDEX systems_workspace_id_name_key ON systems (workspace_id, name)
    WHERE deleted_at IS NULL;
