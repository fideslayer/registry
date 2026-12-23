---
"registry": patch
---

The pull request verdict and `missing-runs` accept an optional `repository_id`. When more than one repository of a System has the commit and `repository_id` is missing, they answer 400 instead of the verdict of an arbitrary repository.
