---
"registry": patch
---

Make list routes fast: ask Auth Service once per System, in parallel. Compress responses with gzip and let browsers cache the CORS preflight.
