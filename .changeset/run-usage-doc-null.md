---
"registry": patch
---

Document that a Run's `usage` arrives only with its submitted result and is `null` until then or when not reported. The field now also deserializes when the key is missing.
