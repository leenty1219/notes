---
title: "remove(pendingRecordZoneChanges:)"
path: /documentation/cloudkit/cksyncengine-5sie5/state-swift.class/remove(pendingrecordzonechanges:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/state-swift.class/remove(pendingrecordzonechanges:)
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# remove(pendingRecordZoneChanges:)

*Instance Method*

Removes the specified record zone changes from the state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final func remove(pendingRecordZoneChanges: [CKSyncEngine.PendingRecordZoneChange])
```

## Parameters

- `pendingRecordZoneChanges`: An array of record zone changes.

## Discussion

Use this method when you no longer want the sync engine to send certain pending changes.

## See Also

### Manipulating pending changes

- [`add(pendingDatabaseChanges:)`](add(pendingdatabasechanges_)~ba8ecd.md) — Adds the specified database changes to the state.
- [`remove(pendingDatabaseChanges:)`](remove(pendingdatabasechanges_)~c2bdb3.md) — Removes the specified database changes from the state.
- [`CKSyncEngine.PendingDatabaseChange`](../pendingdatabasechange.md) — Describes an unsent database modification.
- [`add(pendingRecordZoneChanges:)`](add(pendingrecordzonechanges_)~a7498f.md) — Adds the specified record zone changes to the state.
- [`CKSyncEngine.PendingRecordZoneChange`](../pendingrecordzonechange.md) — Describes an unsent record modification.
