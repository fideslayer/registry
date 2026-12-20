---
"registry": patch
---

The registry database gets a run_artifacts table that records each evidence file a local agent uploads to a Run. The upload route follows in a later change. Deleting a workspace also removes its run_artifacts rows.
