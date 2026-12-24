---
"registry": patch
---

The verdict, missing-runs and not-applicable routes accept `repository` (`owner/name`) for a user caller, so a registry page link works in a System with many linked repositories. A `repository_id` wins. A name that no linked repository has is answered like an unlinked `repository_id`.
