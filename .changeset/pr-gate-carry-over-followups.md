---
"registry": patch
---

Finish the review follow-ups of the PR gate carry-over: a carried-over approval needs a pull_request event, the earlier-commit query uses a partial index on the pull request number, the held-gate log names the commit of its Run, and a missing GitHub App is logged. The test App key is generated at test time instead of being tracked in the repository.
