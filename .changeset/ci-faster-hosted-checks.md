---
"registry": patch
---

CI installs cargo-deny, cargo-nextest and foldercheck as prebuilt binaries and reuses Rust build output between runs. Superseded pull request runs of the foldercheck and gitleaks workflows are cancelled.
