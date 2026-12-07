---
title: "CKDatabase.DatabaseChange"
path: /documentation/cloudkit/ckdatabase/databasechange
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/databasechange
kind: enum
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# CKDatabase.DatabaseChange

*Enumeration*

Objects that indicate the type of database change.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
enum DatabaseChange
```

## Topics

### Modifications

- [`CKDatabase.DatabaseChange.Modification`](databasechange/modification.md) — A database change that represents the modification of a record zone.

### Deletions

- [`CKDatabase.DatabaseChange.Deletion`](databasechange/deletion.md) — A database change that represents the deletion of a record zone.

## See Also

### Fetching Changes

- [`databaseChanges(since:resultsLimit:)`](databasechanges(since_resultslimit_)~92e3c7.md) — Fetches all modified record zones and returns them to an awaiting caller.
- [`fetchDatabaseChanges(since:resultsLimit:completionHandler:)`](fetchdatabasechanges(since_resultslimit_completionhandler_)~fc07f5.md) — Fetches all modified record zones and delivers them to a completion handler.
- [`recordZoneChanges(inZoneWith:since:desiredKeys:resultsLimit:)`](recordzonechanges(inzonewith_since_desiredkeys_resultslimit_)~7ee862.md) — Fetches all modified records from a specific record zone and returns them to an awaiting caller.
- [`fetchRecordZoneChanges(inZoneWith:since:desiredKeys:resultsLimit:completionHandler:)`](fetchrecordzonechanges(inzonewith_since_desiredkeys_resultslimit_completionhandler_)~326d6c.md) — Fetches all modified records from a specific record zone and delivers them to a completion handler.
- [`CKDatabase.RecordZoneChange`](recordzonechange.md) — Objects that indicate the type of record zone change.
