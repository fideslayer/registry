---
"registry": patch
---

Uploaded run artifacts are listed by creation time, with ties broken by artifact id. An uploaded file is found by its unique path, and its owning Run is then checked against the Runs the caller may read, so the query has no `IN` list.
