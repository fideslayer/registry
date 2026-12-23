---
"registry": patch
---

The GitHub App installation token cache keys tokens by App id, mints one token for concurrent misses, and evicts a token that GitHub answers with 401.
