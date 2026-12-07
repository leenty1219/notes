---
title: "CKSyncEngine.PendingDatabaseChange"
path: /documentation/cloudkit/cksyncengine-5sie5/pendingdatabasechange
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/pendingdatabasechange
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.PendingDatabaseChange

*Enumeration*

Describes an unsent database modification.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum PendingDatabaseChange
```

## Topics

### Database change types

- [`CKSyncEnginePendingDatabaseChangeType`](../cksyncenginependingdatabasechangetype.md) — Describes the type of a pending database change.

### Identifying and comparing changes

- [`==(_:_:)`](pendingdatabasechange/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two values are equal.

### Debugging the change

- [`description`](pendingdatabasechange/description.md) — A textual description of the change that’s suitable for logging.

### Enumeration Cases

- [`CKSyncEngine.PendingDatabaseChange.deleteZone(_:)`](pendingdatabasechange/deletezone(__)~6acfd6.md) — A pending deletion of a zone from the server.
- [`CKSyncEngine.PendingDatabaseChange.saveZone(_:)`](pendingdatabasechange/savezone(__)~43ce10.md) — A pending save of a zone to the server.

### Default Implementations

- [CustomStringConvertible Implementations](pendingdatabasechange/customstringconvertible-implementations.md)
- [Equatable Implementations](pendingdatabasechange/equatable-implementations.md)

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
- [`add(pendingRecordZoneChanges:)`](state-swift.class/add(pendingrecordzonechanges_)~a7498f.md) — Adds the specified record zone changes to the state.
- [`remove(pendingRecordZoneChanges:)`](state-swift.class/remove(pendingrecordzonechanges_)~5453eb.md) — Removes the specified record zone changes from the state.
- [`CKSyncEngine.PendingRecordZoneChange`](pendingrecordzonechange.md) — Describes an unsent record modification.
