---
"registry": patch
---

Tidy the artifact upload gateway tests: keep their shared imports in the parent test file, tear the upload fixture down even when an assert fails, and cover refused signed links for a bad signature, a wrong key and a passed expiry.
