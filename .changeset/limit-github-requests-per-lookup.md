---
"registry": patch
---

A verdict request without `repository_id` asks GitHub about five linked repositories at most. When more than five linked repositories have no record of the commit, only a Run of the commit can answer: when exactly one linked repository has a record of the commit and that record is a Run, its verdict is the answer; otherwise the answer is 400 and asks for `repository_id`. A commit that a repository does not have is no longer logged as an error.
