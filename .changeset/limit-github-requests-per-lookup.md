---
"registry": patch
---

A verdict request without `repository_id` asks GitHub about five linked repositories at most. When more repositories have no record of the commit, the answer is 400 and asks for `repository_id`. A commit that a repository does not have is no longer logged as an error.
