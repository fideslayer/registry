---
"registry": patch
---

A verdict request without `repository_id` now works for a System with many linked repositories when exactly one of them has a record of the commit and that record is a Run.
No other repository is asked. The answer names the repository of that Run, also when its gate is off: then the answer is "approved, enforcement off" and `repository` names that repository. This narrows the 400 that the earlier note about five linked repositories describes.
