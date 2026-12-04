---
id: 01M8WWQHY2HRGGNPNC9F46KNH8
type: rule
created: 2026-12-03
updated: 2026-12-03
---

When the user says "找原因", investigate read-only and give evidence-backed conclusions; do not write code or propose extra debug logs. If data is missing, say what is missing and ask the user for it. For display bugs, work backwards from what is shown on screen, not from upload or sync logic. Before restoring a deleted condition, check git log/blame for why it was removed. Compare with the already-working path (for example income and expense) before choosing a fix.
