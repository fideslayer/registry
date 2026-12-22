---
"registry": minor
---

Set `pr_gate_enforcement` and `approval_scope` for one linked repository with `PUT /systems/{system_id}/github-repositories/{repository_id}`. An absent field keeps the stored value, and `null` returns to the value of the System. A change publishes the checks of the open pull requests of that repository again.
