---
"registry": patch
---

Give the shared HTTP client a 30 second timeout, so a hung GitHub call fails and is logged instead of waiting forever. The run start call waits up to 120 seconds. A failed run manager call writes a plain reason into the Run report, not the manager address.
