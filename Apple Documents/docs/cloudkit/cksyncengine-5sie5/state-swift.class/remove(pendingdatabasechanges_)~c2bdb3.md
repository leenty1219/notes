---
title: "remove(pendingDatabaseChanges:)"
path: /documentation/cloudkit/cksyncengine-5sie5/state-swift.class/remove(pendingdatabasechanges:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/state-swift.class/remove(pendingdatabasechanges:)
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# remove(pendingDatabaseChanges:)

*Instance Method*

Removes the specified database changes from the state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final func remove(pendingDatabaseChanges: [CKSyncEngine.PendingDatabaseChange])
```

## Parameters

- `pendingDatabaseChanges`: An array of database changes.

## Discussion

Use this method when you no longer want the sync engine to send certain pending changes.

## See Also

### Manipulating pending changes

- [`add(pendingDatabaseChanges:)`](add(pendingdatabasechanges_)~ba8ecd.md) — Adds the specified database changes to the state.
- [`CKSyncEngine.PendingDatabaseChange`](../pendingdatabasechange.md) — Describes an unsent database modification.
- [`add(pendingRecordZoneChanges:)`](add(pendingrecordzonechanges_)~a7498f.md) — Adds the specified record zone changes to the state.
- [`remove(pendingRecordZoneChanges:)`](remove(pendingrecordzonechanges_)~5453eb.md) — Removes the specified record zone changes from the state.
- [`CKSyncEngine.PendingRecordZoneChange`](../pendingrecordzonechange.md) — Describes an unsent record modification.
