---
"registry": patch
---

The Flow layout validation renders private flow instructions only in an isolated browser: `FLOW_BUDGET_CHROMIUM` when set, else the Docker image's `flow-budget-browser` wrapper. A host without either fails closed with the same error instead of running a browser found on `PATH` without isolation. `scripts/setup.sh` sets `FLOW_BUDGET_CHROMIUM` for developer and CI test runs, including Google Chrome in `/Applications` on macOS.
