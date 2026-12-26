---
"registry": patch
---

The staging image workflow reports a failed start of the infrastructure staging apply as an error annotation and a job summary line that names the commit, instead of a warning. The run still succeeds, because production trusts it. The dispatch step is documented with the scope of its token.
