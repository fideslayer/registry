---
"registry": patch
---

A GitHub webhook that is dropped because its repository is not linked to exactly one System, or whose link has a non-numeric repository id, is now logged at ERROR, not WARN. The check is still not posted.
