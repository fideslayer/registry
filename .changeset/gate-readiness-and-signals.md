---
"registry": patch
---

The container gate (`scripts/gate/docker-gate.sh`) fails when PostgreSQL never accepts TCP connections, cleans up on INT, TERM and HUP as well as on exit, and no longer installs an unused PostgreSQL server and client in its image.
