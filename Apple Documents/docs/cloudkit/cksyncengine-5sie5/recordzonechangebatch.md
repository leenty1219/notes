---
title: "CKSyncEngine.RecordZoneChangeBatch"
path: /documentation/cloudkit/cksyncengine-5sie5/recordzonechangebatch
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/recordzonechangebatch
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.RecordZoneChangeBatch

*Structure*

A type that contains the record changes for a single send operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct RecordZoneChangeBatch
```

## Topics

### Creating a batch

- [`init(pendingChanges:recordProvider:)`](recordzonechangebatch/init(pendingchanges_recordprovider_)~c9cbfa.md) — Creates a batch of records to modify using the provided record zone changes.
- [`CKSyncEngine.PendingRecordZoneChange`](pendingrecordzonechange.md) — Describes an unsent record modification.
- [`init(recordsToSave:recordIDsToDelete:atomicByZone:)`](recordzonechangebatch/init(recordstosave_recordidstodelete_atomicbyzone_)~0eb1da.md) — Creates a batch of records to modify.

### Managing atomicity

- [`atomicByZone`](recordzonechangebatch/atomicbyzone.md) — A Boolean value that determines whether CloudKit modifies records atomically by record zone.

### Managing the records

- [`recordIDsToDelete`](recordzonechangebatch/recordidstodelete.md) — The record identifiers of the records to delete.
- [`recordsToSave`](recordzonechangebatch/recordstosave.md) — The records to save.

### Debugging the batch

- [`description`](recordzonechangebatch/description.md) — The textual description of the batch that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](recordzonechangebatch/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sending changes

- [`nextRecordZoneChangeBatch(_:syncEngine:)`](../cksyncenginedelegate-1q7g8/nextrecordzonechangebatch(__syncengine_)~acfac5.md) — Asks the delegate to provide the next set of record changes to send to the server.
- [`CKSyncEngine.SendChangesContext`](sendchangescontext.md) — The context of an attempt to send changes to the server.
