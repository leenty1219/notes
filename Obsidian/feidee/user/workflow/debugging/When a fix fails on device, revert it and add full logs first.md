---
id: 01M8WWQHXVJSM52MNNHS4MZSNF
type: rule
created: 2026-12-03
updated: 2026-12-03
---

If a fix does not work on a real device, revert it, log the whole chain in one pass (entry, checks, filtering, upload, write-back, resync, device model, OS version, touched view), then decide from the logs. Do not stack a second guess. Use one identical prefix for all logs of one issue (for example [TimeDebug]) with no sub-tags, and a // TODO: - marker. If logs do not appear, look at code, build config and log channel; never blame the user's build or install.
