---
"registry": patch
---

A verdict request whose GitHub pull request lookup fails now answers 502 and asks to try again, instead of answering "no run" as if no pull request existed. A query string that cannot be read gets the standard error body, and a Run that cannot be read back is a server error with a trace code.
