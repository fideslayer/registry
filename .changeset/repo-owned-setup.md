---
"registry": patch
---

The repository owns its setup. `scripts/setup.sh` installs the Rust tools, starts the throwaway test PostgreSQL and finds a browser for the flow layout tests. CI and the foldercheck workflow run these scripts instead of their own install steps.
