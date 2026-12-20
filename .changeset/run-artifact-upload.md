---
"registry": patch
---

Accept one evidence file per call from a local agent with `POST /api/v1/runs/{run_id}/artifacts`. The JSON body carries base64 data for a screenshot, build log or test summary (png, jpeg, plain text or JSON, up to 5 MiB). Uploaded files appear in run evidence, the Screenshots slot and the manifest, and signed artifact links serve them. `submit_run_result` now tells agents to upload first and cite the returned url with `evidence_kinds`.
