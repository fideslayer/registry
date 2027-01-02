---
"registry": minor
---

Relay browser telemetry of signed-in users with `POST /api/v1/client-telemetry`. It accepts only a fixed list of span names, attributes and error codes, limits each user and the whole instance, and exports only to the OTLP endpoint that the operator sets.
