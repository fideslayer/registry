---
"registry": patch
---

Reset the replica role after a failed delete in the PR validation not-found test, report the delete error first, and fail clearly when the test database user is not a superuser.
