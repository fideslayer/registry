---
"registry": patch
---

CI installs cargo-deny and cargo-nextest from pinned release archives, caches the Rust tools, and skips tools already at their pinned version, so tool setup takes seconds. CI reuses Rust build output between runs, and runs outside pull requests save it. Superseded pull request runs of the foldercheck and gitleaks workflows are cancelled.
