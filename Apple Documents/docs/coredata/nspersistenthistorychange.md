---
title: "NSPersistentHistoryChange"
path: /documentation/coredata/nspersistenthistorychange
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychange
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryChange

*Class*

A change representing the insertion, update, or deletion of a managed object in the persistent store.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class NSPersistentHistoryChange
```

## Mentioned in

- [Consuming relevant store changes](consuming-relevant-store-changes.md)

## Topics

### Inspecting Change Metadata

- [`fetchRequest`](nspersistenthistorychange/fetchrequest.md) — A fetch request that has the persistent history change as the entity.
- [`entityDescription`](nspersistenthistorychange/entitydescription.md) — The entity description of the persistent history change entity.
- [`entityDescription(with:)`](nspersistenthistorychange/entitydescription(with_)~97af14.md) — Requests an entity description for the managed object type affected by the change using the provided context.

### Inspecting Change Details

- [`changeID`](nspersistenthistorychange/changeid.md) — The change’s numeric identifier.
- [`changeType`](nspersistenthistorychange/changetype.md) — The type of change to the managed object in the persistent store.
- [`NSPersistentHistoryChangeType`](nspersistenthistorychangetype.md) — The types of changes to managed objects reflected in persistent history.
- [`changedObjectID`](nspersistenthistorychange/changedobjectid.md) — The identifier of the managed object that changed. (swift) Declaration: @property(readonly, copy) NSManagedObjectID *changedObjectID; (objc) Availability: iOS: 11.0 — iPadOS: 11.0 — Mac Catalyst: 13.1 — macOS: 10.13 — tvOS: 11.0 — vision...
- [`tombstone`](nspersistenthistorychange/tombstone.md) — A dictionary of attributes marked for preservation after deletion, and their values when deleted.
- [`transaction`](nspersistenthistorychange/transaction.md) — The persistent history transaction containing this change.
- [`updatedProperties`](nspersistenthistorychange/updatedproperties.md) — The set of properties that were updated on the managed object.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Reading History

- [`NSPersistentHistoryTransaction`](nspersistenthistorytransaction.md) — A set of changes in the persistent history based on a context save or batch operation.
