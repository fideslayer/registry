---
"registry": patch
---

Add short-lived signed artifact links: workspace members request a link that stays valid for 300 seconds, and the link serves the artifact without a token. The request span logs only the path, so the link signature never reaches request logs.
