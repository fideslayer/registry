---
"registry": patch
---

Lock the Run row before the write in review updates and soft deletes, and refuse a Run that no longer belongs to the authorized Flow. A soft delete now checks the Run status under the same lock.
