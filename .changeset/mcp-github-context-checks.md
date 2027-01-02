---
"registry": patch
---

MCP `create_run_for_flow` now refuses a `github.repository` name that differs from the repository linked to the flow's System, and the `github.repository` schema refuses the names `.` and `..`. `retry_run` stops with an error when the stored GitHub context of the Run is partly empty, instead of starting a run without it.
