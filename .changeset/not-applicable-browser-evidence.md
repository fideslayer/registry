---
"registry": patch
---

Browser evidence slots (`playwright-trace` and `screenshot`) are now `not_applicable` in an evidence report when the Flow has no browser steps, instead of `missing` or `blocked`. A Flow is treated as using a browser unless its instructions name an API call (curl, http, api, endpoint) and no browser action or Flow call, and it has no screenshot requirement. A present artifact stays `ready`, and a Flow with browser steps still requires both slots.
