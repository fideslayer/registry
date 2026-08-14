-- A System display name is unique only inside its owning workspace.
ALTER TABLE systems DROP CONSTRAINT IF EXISTS systems_name_key;
CREATE UNIQUE INDEX systems_workspace_id_name_key ON systems (workspace_id, name);
