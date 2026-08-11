# FidesLayer Registry

The Registry is FidesLayer's product API service. It owns product state that is
not part of the agent runtime itself:

- flow definitions
- run records
- human review decisions
- persisted manager snapshots for evidence review
- local artifact reads under `/artifacts/*`

The runtime execution boundary stays in the [runtime-manager repository](https://github.com/fideslayer/runtime-manager); this service calls that manager over HTTP when a run starts, stops, or refreshes status.

## Run locally

```sh
cargo run
```

Local configuration is documented in [`.env.example`](./.env.example).
Copy it to `.env` and load it in the shell before starting the API.

## Observability

Registry always emits structured logs. To export request spans through its existing
Axum `TraceLayer`, configure either standard OTLP endpoint variable:

- `OTEL_EXPORTER_OTLP_ENDPOINT` (for example, `http://collector:4318`)
- `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` (for example,
  `http://collector:4318/v1/traces`)

OTLP is optional and uses OTLP/HTTP protobuf, so it works with any compatible
collector or backend. It is disabled without an endpoint. This operational
tracing does not change the product's persisted run `traceparent` metadata.

## Database migrations

The API uses SQLite locally and applies all schema changes through Refinery.
Checked-in migrations live in [`migrations/`](./migrations/). Do not edit
production schemas manually or add boot-time `CREATE TABLE IF NOT EXISTS` logic.
Application CRUD uses SeaQuery through the shared `rusqlite` adapter; new direct
SQL should not be added to storage code. Existing `rusqlite` queries are
transitional and are migrated incrementally when their storage module is
touched. Refinery migration files are the explicit SQL exception.
The application runs the migration manager before serving requests. Verify
migration behavior with the test suite:

```sh
cargo test
```

Schema changes must include a new versioned migration and be verified against a
clean database and a database containing existing data.

Required Auth Service production configuration:

- `AUTH_SERVICE_URL=http://auth-service:8788`
- `AUTH_SERVICE_API_KEY=<shared Auth Service key>`

Registry delegates bearer-token validation to `POST ${AUTH_SERVICE_URL}/v1/verify`, forwarding the request's `Authorization: Bearer *** header and its service key as `X-Auth-Service-Key`. Auth Service is the only component in this boundary that validates Auth0 JWTs/JWKS. Registry consumes the trusted principal response and still applies its local System membership and product ABAC authorization.

### System workspace boundary

Auth Service owns canonical persisted Workspace metadata and resolves Workspace membership through OpenFGA. Registry stores the opaque `workspace_id` alongside every System but never treats an Auth0 workspace claim, browser state, or that stored ID alone as authorization.

- `GET /api/v1/workspaces` proxies `GET ${AUTH_SERVICE_URL}/v1/workspaces`, forwarding the caller bearer token and Registry's server-only `X-Auth-Service-Key`. It returns Auth Service's Workspace array without exposing that service key to the browser.
- `POST /api/v1/systems` first calls `GET ${AUTH_SERVICE_URL}/v1/workspaces/{workspace_id}` with the bearer token and service key. Auth Service must authorize the caller for that persisted, active Workspace before Registry writes anything.
- Registry then asks `POST ${AUTH_SERVICE_URL}/v1/resources/owner` to grant the creator's System-owner relationship before inserting the System. A failed owner grant therefore cannot leave a persisted System that lacks an owner.
- `GET`, `PUT`, and `DELETE /api/v1/systems/{system_id}`, and each candidate in `GET /api/v1/systems`, call `POST ${AUTH_SERVICE_URL}/v1/authorize` using the System's persisted `workspace_id`. Auth Service denials are enforced as Registry denials; workspace IDs received from the browser are never used for existing Systems.

The integration requires Auth Service Workspace routes (`GET /v1/workspaces/{workspace_id}`) and the existing owner/authorization routes. All are private calls requiring both `Authorization: Bearer <token>` and `X-Auth-Service-Key`; Registry intentionally uses plain HTTP rather than an unmerged generated SDK.

Browser origins must be allowlisted with `API_CORS_ALLOWED_ORIGINS`, for example `https://app.fideslayer.com` in production or `http://localhost:5173,http://127.0.0.1:5173` for local development.

## HTTP surface

Swagger/OpenAPI is the canonical REST endpoint inventory:

- `GET /swagger-ui` — interactive Swagger UI for the product API
- `GET /api-docs/openapi.json` — machine-readable OpenAPI JSON

The OpenAPI document covers the root service endpoints plus every mounted `/api` and `/api/v1` product route, including Flows, Validations, Runs, Evidence, Schedules, System members, Settings, MCP, and artifact reads.

## FidesLayer MCP

The unified product MCP endpoint is `POST /mcp`. It identifies itself as
`FidesLayer MCP` (`fideslayer-mcp`) and exposes Flow, Run, Report, and Evidence
capabilities through `tools/list` and `tools/call`. Read-only tools are enabled
by default; mutating tools require `MCP_API_KEY` and explicit
`MCP_MUTATING_TOOLS_ENABLED=true`.

For production deployments, set `MCP_REQUIRE_AUTH=true` and provide
`MCP_GATEWAY_CONTEXT_SECRET` through the deployment secret store. The trusted
gateway signs `v1` contexts with a SHA-256 message authentication code over newline-separated
`version`, `principal_sub`, `workspace_id`, `issued_at`, and `nonce`; it sends
the values in the corresponding `x-fideslayer-context-*` headers. Contexts are
accepted for at most 60 seconds and are resolved against persisted System
membership before a read tool returns data. `MCP_API_KEY` remains reserved for
explicitly enabled mutating tools.
