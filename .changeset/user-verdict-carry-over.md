---
"registry": patch
---

The verdict of `GET /api/v1/systems/{system_id}/pr-validations` for a user session now carries over an approval from an earlier commit of the same pull request, as it does for the GitHub Actions token. The registry finds the open pull request with the requested commit as head through the GitHub App, so the web page and the GitHub check show the same status.
