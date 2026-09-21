# FidesLayer Registry

The Registry is FidesLayer's product API service. It owns product state that is
not part of the agent runtime itself:

- flow definitions
- run records
- human review decisions
- persisted manager snapshots for evidence review
- local artifact reads under `/artifacts/*`

The runtime execution boundary stays in the [runtime-manager repository](https://github.com/fideslayer/runtime-manager); this service calls that manager over HTTP when a run starts, stops, or refreshes status.

## Run handling

Creating a manual Run persists a `ready` work item; it does not launch an
agent. The user then selects how that work item will be handled:

- `local_agent` hands the Run to the user's own local agent, such as Claude
  Code or Codex. Registry records that selection and leaves the Run `ready`.
  It does not call Runtime Agent Manager, launch a process, or manage the
  user's agent.
- `remote` hands the Run to FidesLayer's configured Runtime Agent Manager.
  Registry records the manager's startup state and continues to track the Run.

An external local agent can read the persisted Flow and Run through the
authorized product API or MCP surface. Reporting an external agent's result is
an integration concern; selecting `local_agent` alone never implies that
FidesLayer executed or verified the work.

## Run locally

Registry requires PostgreSQL for durable product state. Copy [`.env.example`](./.env.example)
to `.env`, replace the PostgreSQL placeholder credentials, and load it into the
shell before starting the API:

```sh
set -a
source .env
set +a
cargo run
```

For the full local product stack, use the `api-postgres` service in the
[infrastructure Compose configuration](https://github.com/fideslayer/infrastructure/blob/main/deploy/compose/compose.yaml).
Compose provides Registry the internal `API_DATABASE_URL`; host-run Registry
uses the local PostgreSQL URL in `.env`.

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

Registry uses PostgreSQL in every environment and applies all schema changes
through Refinery. Checked-in migrations live in [`migrations/`](./migrations/).
Do not edit deployed schemas manually or add boot-time `CREATE TABLE IF NOT
EXISTS` logic.

Application CRUD uses SeaQuery with the PostgreSQL binder. New storage queries
must use the shared query-builder helpers rather than handwritten SQL strings.
Existing direct SQL is transitional and is migrated incrementally when the
storage module is touched. Versioned Refinery migration files are the explicit
SQL exception.

Registry runs migrations before serving requests. The test suite requires
`TEST_DATABASE_URL` to name a PostgreSQL database on a server where its role can
create isolated test databases:

```sh
set -a
source .env
set +a
cargo nextest run --locked
```

Every schema change must add a versioned migration and be verified against both
a clean database and a database containing existing data.

Required Auth Service production configuration:

- `AUTH_SERVICE_URL=http://auth-service:8788`
- `AUTH_SERVICE_API_KEY=<shared Auth Service key>`

Registry delegates bearer-token validation to `POST ${AUTH_SERVICE_URL}/v1/verify`, forwarding a redacted `Authorization` bearer header and its service key as `X-Auth-Service-Key`. Auth Service is the only component in this boundary that validates Auth0 JWTs/JWKS. Registry consumes the trusted principal response and still applies its local System membership and product ABAC authorization.

### System workspace boundary

Auth Service owns canonical persisted Workspace metadata and resolves Workspace membership through its workspace-scoped authorization policy. Registry stores the opaque `workspace_id` alongside every System but never treats an Auth0 workspace claim, browser state, or that stored ID alone as authorization.

- `GET /api/v1/workspaces` proxies `GET ${AUTH_SERVICE_URL}/v1/workspaces`, forwarding the caller bearer token and Registry's server-only `X-Auth-Service-Key`. It returns Auth Service's Workspace array without exposing that service key to the browser.
- `POST /api/v1/systems` first calls `GET ${AUTH_SERVICE_URL}/v1/workspaces/{workspace_id}` with the bearer token and service key. Auth Service must authorize the caller for that persisted, active Workspace before Registry writes anything.
- Registry persists the System only after Auth Service authorizes the caller for the requested Workspace. Product-owned System data remains in Registry; Auth Service is not asked to create a generic resource-owner relationship.
- `GET`, `PUT`, and `DELETE /api/v1/systems/{system_id}`, and each candidate in `GET /api/v1/systems`, call `POST ${AUTH_SERVICE_URL}/v1/authorize` using the System's persisted `workspace_id`. Auth Service denials are enforced as Registry denials; workspace IDs received from the browser are never used for existing Systems.

The integration requires Auth Service Workspace routes (`GET /v1/workspaces/{workspace_id}`) and the authorization route. All are private calls requiring a redacted `Authorization` bearer header and `X-Auth-Service-Key`; Registry intentionally uses plain HTTP rather than an unmerged generated SDK.

Browser origins must be allowlisted with `API_CORS_ALLOWED_ORIGINS`, for example `https://app.fideslayer.com` in production or `http://localhost:5173,http://127.0.0.1:5173` for local development.

## Workspace transfers

Registry owns the workspace transfer boundary. Authorized callers can export
portable Registry-owned project data and import it into an authorized
destination Workspace:

- `GET /api/v1/workspaces/{workspace_id}/export` returns a document whose
  version is the Registry-owned `semver::Version` `2.0.0`, serialized as a
  Semantic Version string, containing Systems with their Flows and system-scoped
  Environments.
  The document has no source IDs or timestamps. Systems and Flows are ordered
  by lowercase name, then exact name and all exported content (Flows compare
  instructions then optional Mermaid; Systems compare Environments then
  canonical Flows). Environment keys are lexical. Equal exported content is
  interchangeable; internal IDs and source iteration order never break ties.
  JSON schema properties are emitted with `name` first when present,
  `environments` second when present, then all remaining properties in lexical
  A-Z order: root `systems`, `version`; System `name`, `environments`, `flows`;
  Flow `name`, `instructions`, optional `mermaid_flowchart`; Environment `prompt`.
  Environment map entries always remain lexical, even entries named `name` or
  `environments`. This order applies to compact and pretty serialization of the
  typed REST export; clients reserializing through unordered objects must preserve it.
  The separately deployed MCP Gateway currently parses responses into sorted
  JSON maps and reserializes them, so its tool-result text does not yet preserve
  this priority property order. Use the REST export for canonical file bytes.
  Instructions, Mermaid source, and Environment prompts are preserved verbatim.
  With unchanged portable content and visibility, serialized exports are byte-stable,
  including after internal identifiers are regenerated. Export is read-only.
- `POST /api/v1/workspaces/{workspace_id}/import` accepts that exact typed
  Semantic Version document. Registry resolves or creates destination Systems by name,
  allocates
  server-owned identifiers for imported Flows, and validates Environment
  ownership.

FidesLayer recommends that each project keep its own version-controlled
`handbook` repository as the GitOps review and history layer for its export.
Clients must not emulate import with individual product mutations, remap opaque
identifiers, or write Registry data directly.
The transfer document must not include credentials, bearer tokens, service
keys, runtime evidence, run history, or database state.

## HTTP surface

Swagger/OpenAPI is the canonical REST endpoint inventory:

- `GET /swagger-ui` and `GET /swagger-ui/` — interactive Swagger UI for the product API
- `GET /api-docs/openapi.json` — machine-readable OpenAPI JSON

The OpenAPI document covers the root service endpoints plus every mounted `/api/v1` product route, including Flows, Validations, Runs, Evidence, System members, Settings, MCP, and artifact reads.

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
