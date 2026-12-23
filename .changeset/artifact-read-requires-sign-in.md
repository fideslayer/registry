---
"registry": patch
---

`GET /artifacts/{path}` now requires a sign-in and serves an artifact only when a run of a System that the caller can view recorded it. It returns 401 without a valid sign-in and 404 for artifacts of other workspaces and for unrecorded files.
