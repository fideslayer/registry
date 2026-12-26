---
"registry": patch
---

Make the errors of POST /api/v1/admin/orphaned-workspaces clear and traceable: a missing service key says to send the x-mcp-api-key header, an Auth Service failure is a 502 that names Auth Service and says nothing was deleted, and a delete that fails midway lists the Workspaces already deleted and the ids to send again. The cause of each refusal and failure is logged with the trace_id that the client receives. Every cleanup run logs one summary line.
