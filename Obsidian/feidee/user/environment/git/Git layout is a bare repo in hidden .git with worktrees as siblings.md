---
id: 01M8WWQX7S3MW6YBEBCKTFKKXG
type: fact
created: 2026-12-03
updated: 2026-12-03
---

The user keeps a bare repo in a hidden .git directory (for example /Users/sui/Desktop/orca/My Money/.git) with all worktree directories next to it. Personal workflow config (Orca, shared Carthage) must not add or change committed files such as orca.yaml or .gitignore; use .git/info/exclude or local scope so teammates are unaffected. For a bug fix that needs no parallel work, edit the target branch directly instead of making a temporary worktree.
