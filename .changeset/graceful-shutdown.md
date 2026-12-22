---
"registry": patch
---

Stop gracefully on SIGTERM and Ctrl-C: drain requests for at most 5 s, then flush traces, logs and metrics for at most 3 s. Log each flush failure or timeout.
