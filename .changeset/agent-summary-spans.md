---
"registry": patch
---

Accept an optional `agent_summary_spans` list when a local agent submits a Run result and return it on the Run. Each span has text, an optional flow id and evidence references to a step key, an artifact, a video range or a log line range. Plain text results stay valid.
