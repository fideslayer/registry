---
"registry": patch
---

The Flow layout tests and validation find a Chromium-compatible browser on macOS and other hosts: `FLOW_BUDGET_CHROMIUM`, then the Docker wrapper, then `google-chrome`, `chromium` or `chromium-browser` on `PATH`, then Google Chrome in `/Applications`. A host without a browser logs the missing setting instead of failing silently.
