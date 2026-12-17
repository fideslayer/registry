---
"registry": patch
---

CI reuses Rust build output between runs, and runs outside pull requests save it. Superseded pull request runs of the foldercheck and gitleaks workflows are cancelled.
