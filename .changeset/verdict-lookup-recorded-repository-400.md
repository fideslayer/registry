---
"registry": patch
---

When a verdict request without `repository_id` finds one linked repository with a recorded "not applicable" decision for the commit, but the System links too many repositories to search, the 400 now names that repository's `repository_id`.
