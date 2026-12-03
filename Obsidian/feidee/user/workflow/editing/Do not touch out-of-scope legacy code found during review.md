---
id: 01M8WWQHXMJ1VT1X3B12BJ5D83
type: rule
created: 2026-12-03
updated: 2026-12-03
---

Historical problems outside the current change (for example an unguarded saveMore()) are only reported, never fixed in passing; revert if already changed. Do not add checks for flows that are disabled or hypothetical: first confirm the entry point is really enabled (not commented out). Pick the semantically right place (such as reset()) over the smallest diff. Prefer unified fixes over patches when several defects are found.
