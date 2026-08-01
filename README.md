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

## HTTP surface

- `GET /health`
- `GET /api/v1/flows`
- `POST /api/v1/flows`
- `GET /api/v1/runs`
- `POST /api/v1/runs/{flow_id}/start`
- `GET /api/v1/runs/{run_id}/evidence`
- `POST /api/v1/runs/{run_id}/stop`
- `POST /api/v1/runs/{run_id}/review`
- `POST /api/v1/runs/{run_id}/archive`
- `POST /api/v1/runs/{run_id}/unarchive`
- `GET /artifacts/{path}`
