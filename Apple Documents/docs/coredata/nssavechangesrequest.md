---
title: "NSSaveChangesRequest"
path: /documentation/coredata/nssavechangesrequest
url: https://developer.apple.com/documentation/coredata/nssavechangesrequest
kind: class
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSSaveChangesRequest

*Class*

An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSSaveChangesRequest
```

## Topics

### Initializing a Request

- [`init(inserted:updated:deleted:locked:)`](nssavechangesrequest/init(inserted_updated_deleted_locked_)~ba20a9.md) — Initializes a save changes request with collections of given changes.

### Getting Information about a Request

- [`insertedObjects`](nssavechangesrequest/insertedobjects.md) — The objects that were inserted into the calling context.
- [`updatedObjects`](nssavechangesrequest/updatedobjects.md) — The objects that were modified in the calling context.
- [`deletedObjects`](nssavechangesrequest/deletedobjects.md) — The objects that were deleted in the calling context.
- [`lockedObjects`](nssavechangesrequest/lockedobjects.md) — The objects that were flagged for optimistic locking on the calling context.

### Initializers

- [`init(insertedObjects:updatedObjects:deletedObjects:lockedObjects:)`](nssavechangesrequest/init(insertedobjects_updatedobjects_deletedobjects_lockedobjects_)~9f19ab.md)

## Relationships

### Inherits From

- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Store Coordination

- [`NSPersistentStoreCoordinator`](nspersistentstorecoordinator.md) — An object that enables an app’s contexts and the underlying persistent stores to work together.
- [`NSPersistentStore`](nspersistentstore.md) — The abstract base class for all Core Data persistent stores.
- [`NSPersistentStoreDescription`](nspersistentstoredescription.md) — A description object used to create and load a persistent store.
- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.
- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.
- [`NSPersistentStoreAsynchronousResult`](nspersistentstoreasynchronousresult.md) — A concrete class used to represent the results of an asynchronous request.
- [`NSAtomicStore`](nsatomicstore.md) — An abstract superclass that you subclass to create a Core Data atomic store.
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStore`](nsincrementalstore.md) — An abstract superclass defining the API through which Core Data communicates with a store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
