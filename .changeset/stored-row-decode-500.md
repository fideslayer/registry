---
"registry": patch
---

A stored or server value that does not decode now answers 500 with a plain text and a trace code, not 400 with the decode text. No part of the value reaches the client.
