---
"registry": patch
---

Give the shared HTTP client a 30 second timeout, so a hung GitHub call fails and is logged instead of waiting forever.
