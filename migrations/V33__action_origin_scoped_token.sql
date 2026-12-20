-- Scoped registry tokens write action origins with credential_type 'scoped_token'; V23 did not allow it, so every
-- Report, Run and Run review write made with one failed after the record was saved. Allow it, keeping the other values.
ALTER TABLE action_origins DROP CONSTRAINT IF EXISTS action_origins_credential_type_check;
ALTER TABLE action_origins ADD CONSTRAINT action_origins_credential_type_check
    CHECK (credential_type IN ('session', 'mcp_oauth', 'api_token', 'scoped_token', 'unknown'));
