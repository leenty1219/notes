---
title: "add(pendingRecordZoneChanges:)"
path: /documentation/cloudkit/cksyncengine-5sie5/state-swift.class/add(pendingrecordzonechanges:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/state-swift.class/add(pendingrecordzonechanges:)
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# add(pendingRecordZoneChanges:)

*Instance Method*

Adds the specified record zone changes to the state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final func add(pendingRecordZoneChanges: [CKSyncEngine.PendingRecordZoneChange])
```

## Parameters

- `pendingRecordZoneChanges`: An array of record zone changes.

## Discussion

Use this method to enable the sync engine to manage your pending record zone changes. For example, when someone makes a change that your app needs to send to the server, use this method to record the change. Then, when creating the change batch for the next send operation, retrieve the pending changes from the [`pendingRecordZoneChanges`](pendingrecordzonechanges.md) property.

If there are no scheduled sync operations when you invoke this method, the sync engine automatically schedules one to send the changes. After the engine sends those changes, it notifies your app’s sync delegate with an event of type [`CKSyncEngine.Event.SentRecordZoneChanges`](../event/sentrecordzonechanges.md).

The sync engine maintains a consistent collection of tracked pending changes, deduplicating them as necessary. The engine removes changes from the list as it sends them, but retains any that fail due to a recoverable error, such as a network issue or exceeding the rate limit.

> **Note**
>
> The order in which you apply record zone changes is important.
>
> For example:
>
> - If you add `.saveRecord(recordA)` then `.deleteRecord(recordA)`, the sync engine discards the save and sends only the delete change.
> - If you add `.deleteRecord(recordA)` then `.saveRecord(recordA)`, the sync engine discards the delete and sends only the save change.

## See Also

### Manipulating pending changes

- [`add(pendingDatabaseChanges:)`](add(pendingdatabasechanges_)~ba8ecd.md) — Adds the specified database changes to the state.
- [`remove(pendingDatabaseChanges:)`](remove(pendingdatabasechanges_)~c2bdb3.md) — Removes the specified database changes from the state.
- [`CKSyncEngine.PendingDatabaseChange`](../pendingdatabasechange.md) — Describes an unsent database modification.
- [`remove(pendingRecordZoneChanges:)`](remove(pendingrecordzonechanges_)~5453eb.md) — Removes the specified record zone changes from the state.
- [`CKSyncEngine.PendingRecordZoneChange`](../pendingrecordzonechange.md) — Describes an unsent record modification.
