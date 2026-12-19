---
"registry": minor
---

Add DELETE /api/v1/workspaces/{workspace_id}: Auth Service calls it with a scoped registry token to delete every Registry row of a deleted Workspace. A retry is safe.
