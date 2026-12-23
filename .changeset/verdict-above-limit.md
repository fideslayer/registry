---
"registry": patch
---

A verdict request without `repository_id` now works for a System with many linked repositories when exactly one of them has a record of the commit and that record is a Run.
The answer then names the repository of that Run, and no other repository is asked. This narrows the 400 that the earlier note about five linked repositories describes.
