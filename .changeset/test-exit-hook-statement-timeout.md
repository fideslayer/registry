---
"registry": patch
---

Test database cleanup at exit now times out a stalled DROP, so it cannot hang the test process.
