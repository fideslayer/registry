# API server

This is the product API service. It owns product state that is not part of the agent runtime itself:

- flow definitions
- run records
- human review decisions
- persisted manager snapshots for evidence review
- local artifact reads under `/artifacts/*`

The runtime execution boundary stays in `runtime-agent-manager`; this service calls that manager over HTTP when a run starts, stops, or refreshes status.

## Run locally

```sh
cargo run --manifest-path server/Cargo.toml
```

Defaults:

- `API_BIND_ADDR=127.0.0.1:8787`
- `API_DATABASE_PATH=data/api.sqlite3`
- `API_ARTIFACTS_DIR=data/artifacts`
- `API_MANAGER_BASE_URL=http://127.0.0.1:5790`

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
