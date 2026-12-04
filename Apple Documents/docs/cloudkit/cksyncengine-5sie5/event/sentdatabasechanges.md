---
title: "CKSyncEngine.Event.SentDatabaseChanges"
path: /documentation/cloudkit/cksyncengine-5sie5/event/sentdatabasechanges
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/sentdatabasechanges
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.SentDatabaseChanges

*Structure*

A type that provides information about a sent batch of database changes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct SentDatabaseChanges
```

## Topics

### Accessing successful changes

- [`deletedZoneIDs`](sentdatabasechanges/deletedzoneids.md) — The unique identifiers of the deleted record zones.
- [`savedZones`](sentdatabasechanges/savedzones.md) — The modified record zones.

### Accessing failed changes

- [`failedZoneDeletes`](sentdatabasechanges/failedzonedeletes.md) — The unique identifiers of the record zones CloudKit is unable to delete, and the reasons why.
- [`failedZoneSaves`](sentdatabasechanges/failedzonesaves.md) — The record zones that CloudKit is unable to modify.
- [`CKSyncEngine.Event.SentDatabaseChanges.FailedZoneSave`](sentdatabasechanges/failedzonesave.md) — A type that describes an unsuccessful attempt to modify a single record zone.

### Debugging the event

- [`description`](sentdatabasechanges/description.md) — A textual description of the event that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](sentdatabasechanges/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Pending local changes

- [`CKSyncEngine.Event.willSendChanges(_:)`](willsendchanges(__)~d24212.md) — The sync engine is about to send changes to the server.
- [`CKSyncEngine.Event.WillSendChanges`](willsendchanges.md) — A type that provides information about an imminent send of local changes.
- [`CKSyncEngine.Event.sentDatabaseChanges(_:)`](sentdatabasechanges(__)~ef1e8b.md) — The sync engine sent a batch of database changes to the server.
- [`CKSyncEngine.Event.sentRecordZoneChanges(_:)`](sentrecordzonechanges(__)~b7e09f.md) — The sync engine sent a batch of record zone changes to the server.
- [`CKSyncEngine.Event.SentRecordZoneChanges`](sentrecordzonechanges.md) — The sync engine finished sending a batch of record zone changes to the server.
- [`CKSyncEngine.Event.didSendChanges(_:)`](didsendchanges(__)~db16cb.md) — The sync engine finished sending changes to the server.
- [`CKSyncEngine.Event.DidSendChanges`](didsendchanges.md) — A type that provides information about a finished send operation.
