---
"registry": patch
---

Give the test database exit hook a connect timeout, fall back to a plain drop only on a syntax error, and report a database that could not be dropped.
