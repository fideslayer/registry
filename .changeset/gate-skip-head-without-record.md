---
"registry": patch
---

The GitHub Actions gate no longer asks GitHub for the pull request head when no earlier Run or "not applicable" record exists. Verdicts stay the same, with one difference: a failed database read now answers 500, also when GitHub would not have confirmed the head (before, it answered "no run").
