---
"registry": patch
---

Normalize API_CORS_ALLOWED_ORIGINS with the url crate so entries match the Origin header browsers send (default port and case dropped), and reject entries with a path, query, fragment, credentials or a non-http scheme at startup.
