---
"registry": patch
---

Review follow-ups for the System GitHub repositories endpoints: `PUT /systems/{system_id}/github-repositories/{repository_id}` trims the repository id as well as the name, `DELETE` refuses a malformed repository id with 400, and the OpenAPI text names the 403 for a System that does not exist.
