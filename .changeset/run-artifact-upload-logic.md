---
"registry": patch
---

Add `POST /api/v1/runs/{run_id}/artifacts`: a local agent uploads one evidence file (png, jpeg, plain text or JSON, up to 5 MiB, as base64 JSON) to a ready Run. Showing the file in evidence and serving it by signed link follow in later changes.
