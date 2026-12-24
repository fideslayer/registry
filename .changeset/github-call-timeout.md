---
"registry": patch
---

A GitHub request now gives up after 15 seconds, and the log says that it timed out. The check-run post has no per-request limit; publishing a check from a run, a webhook or a republish still stops after 30 seconds; the check post of a not-applicable record has no limit. A failed read of a pull request head now answers 503 instead of "no run". A missing permission still answers as before.
