---
"registry": patch
---

Every HTTP error answer is now `{error, code, trace_id}` with the same status as before. Rejected request bodies and unknown routes answer JSON instead of plain text. A wrong Auth Service key is reported as our fault, and server errors no longer show internal detail.
