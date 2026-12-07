---
id: 01M8ZSQRYPR97FAY04HQJTC9GX
type: rule
created: 2026-12-04
updated: 2026-12-04
dontForget: true
replaces: "[[archive/git/ignored-files/Ignore .derived-data-log-122YE3F3 in git
  diffs and reports]]"
---

Files whose names start with `.derived-data-log-` in the repo root (in the MyMoney repo) are unrelated files that are updated while Xcode runs. The suffix after `.derived-data-log-` varies (for example `122YE3F3`). They always show up in `git status` and `git diff`. Neither the AI nor git needs to pay attention to them. Do not mention them in reports, do not warn the user about them, and do not treat them as part of any change.
