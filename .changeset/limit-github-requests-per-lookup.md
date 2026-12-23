---
"registry": patch
---

A verdict request without `repository_id` asks GitHub about five linked repositories at most. When more than five linked repositories have no record of the commit, only records answer, and every linked repository is checked: a repository with its gate on that has no Run and no "not applicable" record of the commit makes the answer 400 that asks for `repository_id`. Otherwise, when exactly one linked repository has a record of the commit and that record is a Run, its verdict is the answer; any other count is also a 400. A commit that a repository does not have is no longer logged as an error.
