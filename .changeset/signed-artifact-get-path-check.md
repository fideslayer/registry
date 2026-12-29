---
"registry": patch
---

Check the artifact path on the signed link GET handler, as the POST that issues links already does, and remove the signed-link test temp root with a drop guard so a failing assert does not leak it.
