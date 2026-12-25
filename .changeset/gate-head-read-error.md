---
"registry": patch
---

The GitHub Actions gate and the not-applicable view now answer with the cause and the repository when they cannot read the pull request head from GitHub, also when the App lacks the permission. Before, the gate answered that the commit has no run, and the view that the record does not exist.
A wrong GitHub App setup now answers with its own text: the fault is ours and a retry does not help.
A pull request or repository that GitHub does not find still answers as before.
