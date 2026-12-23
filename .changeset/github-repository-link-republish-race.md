---
"registry": patch
---

Read the previous GitHub repository link in the same transaction as its write, so two concurrent link requests cannot skip a needed check republish. The System is loaded only for an existing link.
