---
"registry": patch
---

Deleting the only GitHub repository link of a System reads and deletes it in one transaction under the System row lock, so a concurrent PUT cannot make the DELETE answer 404.
