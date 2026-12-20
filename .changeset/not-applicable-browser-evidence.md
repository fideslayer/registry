---
"registry": patch
---

Browser evidence slots (`playwright-trace` and `screenshot`) are now `not_applicable` in an evidence report when the Flow has no browser steps, instead of `missing` or `blocked`. A Flow uses a browser when its evidence requirements include a screenshot, its instructions name a browser action, or it calls another Flow. A present artifact stays `ready`, and a Flow with browser steps still requires both slots.
