---
id: 01M8WWQHZ4WPCC41X8YT09V0GC
type: rule
created: 2026-12-03
updated: 2026-12-03
---

Forwarded review comments can be wrong (line numbers off, wrong ownership). Check each with git blame and the real lines to see whether it comes from this branch, then accept or reject with reasons. When a sub-agent reviewer reports, read the real source yourself and report only verified issues. With "只看代码改动", review only the git diff (git diff HEAD -- covers staged and unstaged) and direct call chains; no Jira, no edits, no build. Always state whether docs need syncing and whether existing tests cover the regression risk. When fixing review issues with a Reviewer bot, loop until both sides agree.
