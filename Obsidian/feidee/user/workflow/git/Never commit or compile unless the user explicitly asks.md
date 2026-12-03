---
id: 01M8WWQHXCEPGQ2KF9GV1RH9SX
type: rule
created: 2026-12-03
updated: 2026-12-03
---

Do not git commit and do not build (including Xcode MCP build) unless the user asks; authorizing one does not authorize the other. After code work, report diff, location and static verification, then wait. Applies to delegated workers too. Never reset, unstage or commit the user's own Cartfile.resolved changes or changes they staged. Lint fixes are not a separate commit; fold them into the feature commit. Docs and AI_Node.md ship with their feature commit.
