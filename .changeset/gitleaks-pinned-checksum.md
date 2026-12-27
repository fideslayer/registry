---
"registry": patch
---

The gitleaks CI job checks its download against a sha256 pinned in the workflow file, not against the checksums file published with the release, so a replaced release archive fails the job.
