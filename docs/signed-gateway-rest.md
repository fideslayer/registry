# Signed Gateway REST authorization

Registry accepts two explicit authentication modes for workspace membership and
System action checks. If an Authorization header exists, it must be a valid
bearer credential; malformed headers never downgrade to signed authentication.
Without Authorization, Registry requires both the configured `MCP_API_KEY` and a
valid HMAC context using `MCP_GATEWAY_CONTEXT_SECRET`. The API key alone does not
identify a user. The signed workspace must match the destination resource.

Registry sends the cryptographically verified subject, workspace, and action to
Auth Service `/v1/service/workspace-actions/check` with the internal
`X-Auth-Service-Key`. Auth Service checks the current persisted membership, role,
and active workspace. It does not accept a role asserted by Registry. Gateway
signs the `user_id` projected by Auth Service, the same identity used by the
membership repository. No external bearer token is forwarded by Gateway.

The existing v1 verifier accepts timestamps from now minus 60 seconds through
now. This change reuses that verifier: it does not add a nonce replay store.
Nonces are signed but are not single-use. Do not claim distributed replay
prevention from this implementation; callers must preserve this documented
limitation until a separately designed request-level replay policy is delivered.

Member read/write and owner-only delete/manage-access decisions follow the
existing Auth Service WorkspaceAction policy. Gateway additionally enforces
external token scopes and effective capabilities before routing mutations.

Regression coverage includes controller/database tests in the
`api_gateway_signed_rest_auth_*` modules. The Gateway repository's
`scripts/signed_rest_e2e.py` exercises real Gateway-generated REST requests,
Registry and Auth Service binaries using temporary RSA credentials and isolated
PostgreSQL databases; it never uses live credentials or user resources.
