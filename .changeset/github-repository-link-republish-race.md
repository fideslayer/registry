---
"registry": patch
---

Read the previous GitHub repository link in the same transaction as its write, so two concurrent link requests cannot skip a needed check republish. A link can no longer be added to a deleted System, and deleting a System removes its links in the same transaction.
