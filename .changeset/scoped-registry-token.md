---
"registry": patch
---

Accept scoped registry tokens from Auth Service. A token is verified locally (EdDSA, JWKS by kid, audience, issuer, expiry and workspace) and its role is checked with Auth Service by subject. The new environment variables are REGISTRY_TOKEN_ISSUER and REGISTRY_SCOPED_TOKEN_JWKS_URL. Auth0 tokens keep the existing path.
