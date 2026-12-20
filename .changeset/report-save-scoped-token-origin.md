---
"registry": patch
---

Allow `scoped_token` as an action origin credential type, so saving a Report with a scoped token no longer answers 500 after the Report is stored, and answer database failures with a plain message while the driver error goes to the server log.
