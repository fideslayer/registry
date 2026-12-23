---
"registry": patch
---

Republish the checks of every open pull request of a linked repository, one page of 100 at a time, instead of only the first page. A settings change that arrives while a republish of the same System or link runs queues one more run instead of starting a task per edit. A System update reads its before-state under the row lock, in the same transaction as the write.
