---
"registry": patch
---

The container gate header (`scripts/gate/docker-gate.sh`) says why `CARGO_INCREMENTAL=0` is set and how to reclaim the `registry-gate-target` volume that already holds incremental data.
