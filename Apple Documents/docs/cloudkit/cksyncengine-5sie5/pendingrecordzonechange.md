---
title: "CKSyncEngine.PendingRecordZoneChange"
path: /documentation/cloudkit/cksyncengine-5sie5/pendingrecordzonechange
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/pendingrecordzonechange
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.PendingRecordZoneChange

*Enumeration*

Describes an unsent record modification.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum PendingRecordZoneChange
```

## Topics

### Record change types

- [`CKSyncEnginePendingRecordZoneChangeType`](../cksyncenginependingrecordzonechangetype.md) — A type of change in a record zone that needs to be sent to the server.

### Debugging the change

- [`description`](pendingrecordzonechange/description.md) — A textual description of the change that’s suitable for logging.

### Enumeration Cases

- [`CKSyncEngine.PendingRecordZoneChange.deleteRecord(_:)`](pendingrecordzonechange/deleterecord(__)~20af28.md) — A pending deletion of a record from the server.
- [`CKSyncEngine.PendingRecordZoneChange.saveRecord(_:)`](pendingrecordzonechange/saverecord(__)~fdfd7d.md) — A pending save of a record to the server.

### Default Implementations

- [CustomStringConvertible Implementations](pendingrecordzonechange/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Manipulating pending changes

- [`add(pendingDatabaseChanges:)`](state-swift.class/add(pendingdatabasechanges_)~ba8ecd.md) — Adds the specified database changes to the state.
- [`remove(pendingDatabaseChanges:)`](state-swift.class/remove(pendingdatabasechanges_)~c2bdb3.md) — Removes the specified database changes from the state.
- [`CKSyncEngine.PendingDatabaseChange`](pendingdatabasechange.md) — Describes an unsent database modification.
- [`add(pendingRecordZoneChanges:)`](state-swift.class/add(pendingrecordzonechanges_)~a7498f.md) — Adds the specified record zone changes to the state.
- [`remove(pendingRecordZoneChanges:)`](state-swift.class/remove(pendingrecordzonechanges_)~5453eb.md) — Removes the specified record zone changes from the state.
