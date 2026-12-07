---
id: 01M8ZSPNY19GH6HXDD4W95TRXF
type: rule
created: 2026-12-04
updated: 2026-12-04
dontForget: true
archived: 2026-12-04
replacedBy: "[[git/ignored-files/Ignore any .derived-data-log file in git diffs
  and reports]]"
---

The repo-root file `.derived-data-log-122YE3F3` (in the MyMoney repo) is an unrelated file that is updated while Xcode runs. It always shows up in `git status` and `git diff`. Neither the AI nor git needs to pay attention to it. Do not mention it in reports, do not warn the user about it, and do not treat it as part of any change.
