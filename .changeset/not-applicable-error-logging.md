---
"registry": patch
---

The not-applicable view reads the records of all linked repositories with one query, and reads pull request heads from GitHub up to five at a time.

The view no longer logs an extra info-level event for its errors. Server errors were already logged at ERROR and still are. A 400, 403 or 404 answer of this view now has no log event of its own.
