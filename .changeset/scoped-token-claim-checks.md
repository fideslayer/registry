---
"registry": patch
---

Scoped registry tokens: JWKS keys with an `alg` other than `EdDSA` or a `use` other than `sig` are no longer used, and tokens get 30 seconds of clock leeway on `exp` and `nbf`. The expected `iss` and `aud` form is now documented in `.env.example`.
