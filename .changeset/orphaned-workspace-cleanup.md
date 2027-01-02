---
"registry": minor
---

Add POST /api/v1/admin/orphaned-workspaces for operators with the service key. A call with no body is a dry run that lists the Workspace ids in the Registry tables that Auth Service no longer has. A real run is `{"dry_run": false, "workspace_ids": [...]}` with ids taken from a dry run: it deletes the data of exactly those Workspaces, only when every one is an orphan at that moment, and leaves other orphans untouched. It deletes nothing when Auth Service fails or leaves an id unanswered, and never touches `legacy-unassigned`.
