---
title: "CKSyncEngine.Event.SentRecordZoneChanges"
path: /documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.SentRecordZoneChanges

*Structure*

The sync engine finished sending a batch of record zone changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct SentRecordZoneChanges
```

## Overview

If a record save succeeded, you should encode the system fields of this record to use the next time you save. See [`encodeSystemFields(with:)`](../../ckrecord/encodesystemfields(with_)~4b3c9b.md).

If a record deletion succeeded, you should remove any local system fields for that record.

If the record change failed, try to resolve the issue causing the error and save the record again if necessary.

## Topics

### Accessing successful changes

- [`deletedRecordIDs`](sentrecordzonechanges/deletedrecordids.md) — The unique identifiers of the deleted records.
- [`savedRecords`](sentrecordzonechanges/savedrecords.md) — The modified records.

### Accessing failed changes

- [`failedRecordDeletes`](sentrecordzonechanges/failedrecorddeletes.md) — The unique identifiers of the records CloudKit is unable to delete, and the reasons why.
- [`failedRecordSaves`](sentrecordzonechanges/failedrecordsaves.md) — The records that CloudKit is unable to modify.
- [`CKSyncEngine.Event.SentRecordZoneChanges.FailedRecordSave`](sentrecordzonechanges/failedrecordsave.md) — A type that describes an unsuccessful attempt to modify a single record.

### Debugging the event

- [`description`](sentrecordzonechanges/description.md) — A textual description of the event that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](sentrecordzonechanges/customstringconvertible-implementations.md)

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
- [`CKSyncEngine.Event.SentDatabaseChanges`](sentdatabasechanges.md) — A type that provides information about a sent batch of database changes.
- [`CKSyncEngine.Event.sentRecordZoneChanges(_:)`](sentrecordzonechanges(__)~b7e09f.md) — The sync engine sent a batch of record zone changes to the server.
- [`CKSyncEngine.Event.didSendChanges(_:)`](didsendchanges(__)~db16cb.md) — The sync engine finished sending changes to the server.
- [`CKSyncEngine.Event.DidSendChanges`](didsendchanges.md) — A type that provides information about a finished send operation.
