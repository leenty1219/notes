---
title: "CKSyncEngineEventType"
path: /documentation/cloudkit/cksyncengineeventtype
url: https://developer.apple.com/documentation/cloudkit/cksyncengineeventtype
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineEventType

*Enumeration*

Describes an event that occurs during a sync operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum CKSyncEngineEventType
```

## Topics

### Event types

- [`CKSyncEngineEventType.stateUpdate`](cksyncengineeventtype/stateupdate.md) — The sync engine updated its state.
- [`CKSyncEngineEventType.accountChange`](cksyncengineeventtype/accountchange.md) — The user signed in or out of their account.
- [`CKSyncEngineEventType.fetchedDatabaseChanges`](cksyncengineeventtype/fetcheddatabasechanges.md) — The sync engine has fetched new database changes from the server.
- [`CKSyncEngineEventType.fetchedRecordZoneChanges`](cksyncengineeventtype/fetchedrecordzonechanges.md) — The sync engine fetched new record zone changes from the server.
- [`CKSyncEngineEventType.sentDatabaseChanges`](cksyncengineeventtype/sentdatabasechanges.md) — The sync engine sent a batch of database changes to the server.
- [`CKSyncEngineEventType.sentRecordZoneChanges`](cksyncengineeventtype/sentrecordzonechanges.md) — The sync engine sent a batch of record zone changes to the server.
- [`CKSyncEngineEventType.willFetchChanges`](cksyncengineeventtype/willfetchchanges.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngineEventType.willFetchRecordZoneChanges`](cksyncengineeventtype/willfetchrecordzonechanges.md) — The sync engine is about to fetch record zone changes from the server for a specific zone.
- [`CKSyncEngineEventType.didFetchRecordZoneChanges`](cksyncengineeventtype/didfetchrecordzonechanges.md) — The sync engine has completed fetching record zone changes from the server for a specific zone.
- [`CKSyncEngineEventType.didFetchChanges`](cksyncengineeventtype/didfetchchanges.md) — The sync engine finished fetching changes from the server.
- [`CKSyncEngineEventType.willSendChanges`](cksyncengineeventtype/willsendchanges.md) — The sync engine is about to send changes to the server.
- [`CKSyncEngineEventType.didSendChanges`](cksyncengineeventtype/didsendchanges.md) — The sync engine finished sending changes to the server.

### Initializers

- [`init(rawValue:)`](cksyncengineeventtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling sync events

- [`handleEvent(_:syncEngine:)`](cksyncenginedelegate-1q7g8/handleevent(__syncengine_)~655859.md) — Tells the delegate to handle the specified sync event.
- [`CKSyncEngine.Event`](cksyncengine-5sie5/event.md) — Describes an event that occurs during a sync operation.
