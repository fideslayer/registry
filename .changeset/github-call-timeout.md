---
"registry": patch
---

A GitHub request now gives up after 15 seconds, and the log says that it timed out. The check-run post has no per-request limit; publishing a check still stops after 30 seconds. A failed read of a pull request head now answers 503 instead of "no run".
