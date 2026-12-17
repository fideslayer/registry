---
"registry": patch
---

CI now runs `cargo deny check` (advisories, licenses, bans and sources) instead of advisories only. Only the licenses that current dependencies use are allowed.
