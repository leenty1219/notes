---
id: 01M8WWP2QR65SX6QPY24XC6NM4
type: procedure
created: 2026-12-03
updated: 2026-12-03
---

Never pick ours/theirs/both for a whole file. First read the common ancestor and both sides' commit diffs to learn each side's intent, then trace the upstream call chain, then decide block by block. Do business code and interface wiring first; doc/ and unit-test conflicts come after that, not skipped. Plain whitespace conflicts can be fixed directly. "Keep mine" applies only to the named conflict point.
