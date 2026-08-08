# API server

This is the product API service. It owns product state that is not part of the agent runtime itself:

- flow definitions
- run records
- human review decisions
- persisted manager snapshots for evidence review
- local artifact reads under `/artifacts/*`

The runtime execution boundary stays in the [runtime-manager repository](https://github.com/fideslayer/runtime-manager); this service calls that manager over HTTP when a run starts, stops, or refreshes status.

## Run locally

```sh
cargo run --manifest-path server/Cargo.toml
```

Local configuration is documented in [`server/.env.example`](./.env.example).
Copy it to `server/.env` and load it in the shell before starting the API.

## Database migrations

The API uses SQLite locally and applies all schema changes through Refinery.
Checked-in migrations live in [`server/migrations/`](./migrations/). Do not edit
production schemas manually or add boot-time `CREATE TABLE IF NOT EXISTS` logic.
Application CRUD uses SeaQuery through the shared `rusqlite` adapter; new direct
SQL should not be added to storage code. Existing `rusqlite` queries are
transitional and are migrated incrementally when their storage module is
touched. Refinery migration files are the explicit SQL exception.
The application runs the migration manager before serving requests:

```sh
cargo test --manifest-path server/Cargo.toml
```

Schema changes must include a new versioned migration and be verified against a
clean database and a database containing existing data.

Required Auth0 production configuration:

- `AUTH0_ISSUER=https://fideslayer.us.auth0.com/`
- `AUTH0_AUDIENCE=<FidesLayer Auth0 API audience>`
- `AUTH0_JWKS_URL=https://fideslayer.us.auth0.com/.well-known/jwks.json`
- `AUTH0_JWT_ALGORITHM=RS256`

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
