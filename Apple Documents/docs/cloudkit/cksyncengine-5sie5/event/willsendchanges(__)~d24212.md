---
title: "CKSyncEngine.Event.willSendChanges(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/event/willsendchanges(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/willsendchanges(_:)
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.willSendChanges(_:)

*Case*

The sync engine is about to send changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case willSendChanges(CKSyncEngine.Event.WillSendChanges)
```

## Discussion

A send operation may send all local changes, only changes to a specific set of records, or only those in a specific record zone. Use this case’s associated value to determine the scope for the current operation. For more information, see [`CKSyncEngine.SendChangesContext`](../sendchangescontext.md).

## See Also

### Pending local changes

- [`CKSyncEngine.Event.WillSendChanges`](willsendchanges.md) — A type that provides information about an imminent send of local changes.
- [`CKSyncEngine.Event.sentDatabaseChanges(_:)`](sentdatabasechanges(__)~ef1e8b.md) — The sync engine sent a batch of database changes to the server.
- [`CKSyncEngine.Event.SentDatabaseChanges`](sentdatabasechanges.md) — A type that provides information about a sent batch of database changes.
- [`CKSyncEngine.Event.sentRecordZoneChanges(_:)`](sentrecordzonechanges(__)~b7e09f.md) — The sync engine sent a batch of record zone changes to the server.
- [`CKSyncEngine.Event.SentRecordZoneChanges`](sentrecordzonechanges.md) — The sync engine finished sending a batch of record zone changes to the server.
- [`CKSyncEngine.Event.didSendChanges(_:)`](didsendchanges(__)~db16cb.md) — The sync engine finished sending changes to the server.
- [`CKSyncEngine.Event.DidSendChanges`](didsendchanges.md) — A type that provides information about a finished send operation.
