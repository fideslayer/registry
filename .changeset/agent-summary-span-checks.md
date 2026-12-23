---
"registry": patch
---

Check `agent_summary_spans` more strictly: blank text, a span about another flow than the Run, a span or evidence list over its limit, and an empty artifact id are refused. An empty spans list is accepted and stored as no spans. Log line ranges start at line 1 in the API contract.
