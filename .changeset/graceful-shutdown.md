---
"registry": patch
---

Stop gracefully on SIGTERM and Ctrl-C: drain requests for at most 5 s, then flush traces, logs and metrics for at most 3 s. Log each flush failure or timeout.

The process exits with an error when the drain limit drops in-flight requests.

The request span attributes `method` and `uri` are now `http.request.method` and `url.path`. Update saved trace queries and dashboards that use the old names.
