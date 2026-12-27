---
"registry": patch
---

Release image builds reuse cached layers. CI checks that every action pin is the commit of the version comment next to it, or an ancestor of that commit when the tag has moved.
