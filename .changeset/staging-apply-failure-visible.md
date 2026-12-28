---
"registry": patch
---

The staging image workflow reports a failed start of the infrastructure staging apply as an error annotation and a job summary line that link the failed run and the gh error, instead of a warning. A failed start also opens or comments on an issue. The run still succeeds, because production trusts it. The dispatch step is documented with the scope of its token.
