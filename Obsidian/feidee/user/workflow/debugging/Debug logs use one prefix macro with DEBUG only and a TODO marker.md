---
id: 01M8WWQJ03G7W2PKKBVJGFS9W1
type: rule
created: 2026-12-03
updated: 2026-12-03
---

Temporary investigation logs get a single prefix header (macro such as BOOK_ORDER_LOG printing [BookOrder]), active only under DEBUG, with // TODO: - so one search clears them. Keep them short. When cleaning up, delete TODO-marked simulation or interception code; pure logging DEBUG code (RCLog, RCSwiftLog) stays unless the user says to remove it. Delete temporary investigation logs on request and restore the pre-change state. Debug capacity simulation latest value: -50MB for both ledger types, Release unaffected.
