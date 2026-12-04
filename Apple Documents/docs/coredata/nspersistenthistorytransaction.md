---
title: "NSPersistentHistoryTransaction"
path: /documentation/coredata/nspersistenthistorytransaction
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytransaction
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryTransaction

*Class*

A set of changes in the persistent history based on a context save or batch operation.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class NSPersistentHistoryTransaction
```

## Mentioned in

- [Consuming relevant store changes](consuming-relevant-store-changes.md)

## Topics

### Requesting Notifications

- [`objectIDNotification()`](nspersistenthistorytransaction/objectidnotification().md) — Obtains a notification for use in merging the transaction’s changes into a managed object context.

### Customizing History Fetch Requests

- [`fetchRequest`](nspersistenthistorytransaction/fetchrequest.md) — A fetch request that has the persistent history transaction as the entity.
- [`entityDescription`](nspersistenthistorytransaction/entitydescription.md) — The entity description of the persistent history transaction entity.
- [`entityDescription(with:)`](nspersistenthistorytransaction/entitydescription(with_)~97af14.md) — Requests an entity description using the provided context for the managed object type affected by the transaction.

### Inspecting Transaction Details

- [`author`](nspersistenthistorytransaction/author.md) — A granular description of the context that made the persistent history change, if available.
- [`bundleID`](nspersistenthistorytransaction/bundleid.md) — The originating bundle’s identifier.
- [`changes`](nspersistenthistorytransaction/changes.md) — The array of persistent history changes.
- [`contextName`](nspersistenthistorytransaction/contextname.md) — The originating context’s name.
- [`processID`](nspersistenthistorytransaction/processid.md) — The originating process’s identifier.
- [`storeID`](nspersistenthistorytransaction/storeid.md) — The originating store’s identifier.
- [`timestamp`](nspersistenthistorytransaction/timestamp.md) — The date of the persistent history change.
- [`token`](nspersistenthistorytransaction/token.md) — The token that represents this transaction in the persistent history.
- [`transactionNumber`](nspersistenthistorytransaction/transactionnumber.md) — The transaction’s numeric identifier.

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

- [`NSPersistentHistoryChange`](nspersistenthistorychange.md) — A change representing the insertion, update, or deletion of a managed object in the persistent store.
