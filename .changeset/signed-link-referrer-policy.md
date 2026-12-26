---
"registry": patch
---

Send `Referrer-Policy: no-referrer` on signed artifact link responses so a link is not leaked in the `Referer` header.
