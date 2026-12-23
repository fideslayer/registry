---
"registry": patch
---

A verdict request without `repository_id` for a System with many linked repositories no longer approves on one Run alone. Above the search limit, a linked repository with its gate on must have a record of the commit (a Run, or a "not applicable" record while the switch is on); otherwise the answer is 400 and asks for `repository_id`, so no other linked repository goes unchecked. Only when exactly one linked repository has a record of the commit and that record is a Run does its verdict count, and no other repository is asked.
