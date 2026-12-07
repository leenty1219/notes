---
title: "CKSyncEngine.Event.sentRecordZoneChanges(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges(_:)
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.sentRecordZoneChanges(_:)

*Case*

The sync engine sent a batch of record zone changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case sentRecordZoneChanges(CKSyncEngine.Event.SentRecordZoneChanges)
```

## See Also

### Pending local changes

- [`CKSyncEngine.Event.willSendChanges(_:)`](willsendchanges(__)~d24212.md) — The sync engine is about to send changes to the server.
- [`CKSyncEngine.Event.WillSendChanges`](willsendchanges.md) — A type that provides information about an imminent send of local changes.
- [`CKSyncEngine.Event.sentDatabaseChanges(_:)`](sentdatabasechanges(__)~ef1e8b.md) — The sync engine sent a batch of database changes to the server.
- [`CKSyncEngine.Event.SentDatabaseChanges`](sentdatabasechanges.md) — A type that provides information about a sent batch of database changes.
- [`CKSyncEngine.Event.SentRecordZoneChanges`](sentrecordzonechanges.md) — The sync engine finished sending a batch of record zone changes to the server.
- [`CKSyncEngine.Event.didSendChanges(_:)`](didsendchanges(__)~db16cb.md) — The sync engine finished sending changes to the server.
- [`CKSyncEngine.Event.DidSendChanges`](didsendchanges.md) — A type that provides information about a finished send operation.
