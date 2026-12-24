---
"registry": patch
---

A verdict request without `repository_id` no longer answers 400 for a commit that an earlier approval of its pull request covers, in a System that links many repositories. When no repository has a record of the commit, GitHub is asked only about the repositories with the gate on that keep approvals, when there are five or fewer of them. A stored or server value that does not decode now answers 500, and no part of the value goes to the client or the log.
