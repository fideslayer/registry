---
"registry": patch
---

Send `Cache-Control: no-store` on every signed artifact link response, so no cache keeps a link or an artifact it unlocks. The signed-link tests restore the signing key through temp-env instead of a hand-made lock.
