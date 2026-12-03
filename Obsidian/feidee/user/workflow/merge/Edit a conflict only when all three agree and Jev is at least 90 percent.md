---
id: 01M8WWP2R6XRTZAJQRREPPQ9Z9
type: rule
created: 2026-12-03
updated: 2026-12-03
---

If main agent, OMP and Jev agree and Jev confidence is 90% or more, edit that block directly. Below 90%, add checkable, non-leading evidence (ancestor, commit diffs, call sites) and ask Jev once more. If still short, report meaning and suggestion without editing. Report agreed batches to the user step by step, not all at the end. Do not git add after resolving; the user reviews the working tree before commit.
