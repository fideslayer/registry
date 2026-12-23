---
"registry": patch
---

The test setup fails loudly. `scripts/setup.sh` exits non-zero when no Chromium-compatible browser is on `PATH`, instead of passing silently. `scripts/setup-postgres.sh` and `scripts/gate/docker-gate.sh` exit non-zero when PostgreSQL does not become ready within 60 seconds. The linecheck step in `checks` fails when `linecheck` is missing, instead of skipping.
