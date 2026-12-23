---
"registry": minor
---

Add POST /api/v1/admin/orphaned-workspaces for operators with the service key: it asks Auth Service which Workspace ids in the Registry tables no longer exist and, only when the body is `{"dry_run": false}`, deletes the data of those Workspaces. A call with no body is a dry run. It deletes nothing when Auth Service fails or leaves an id unanswered, and never touches `legacy-unassigned`.
