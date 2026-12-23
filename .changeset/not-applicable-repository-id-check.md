---
"registry": patch
---

A "not applicable" request with an empty or non-numeric `repository_id` is refused with a 400, and the 409 for an unlinked repository names that id.
