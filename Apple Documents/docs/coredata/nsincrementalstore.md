---
title: "NSIncrementalStore"
path: /documentation/coredata/nsincrementalstore
url: https://developer.apple.com/documentation/coredata/nsincrementalstore
kind: class
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSIncrementalStore

*Class*

An abstract superclass defining the API through which Core Data communicates with a store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSIncrementalStore
```

## Overview

You use this interface to create persistent stores that load and save data incrementally, allowing for the management of large and/or shared datasets.

### Subclassing Notes

#### Methods to Override

In a subclass of `NSIncrementalStore`, you *must* override the following methods to provide behavior appropriate for your store:

- [`loadMetadata()`](nsincrementalstore/loadmetadata().md)
- [`execute(_:with:)`](nsincrementalstore/execute(__with_)~60ab59.md)
- [`newValuesForObject(with:with:)`](nsincrementalstore/newvaluesforobject(with_with_)~35e684.md)
- [`newValue(forRelationship:forObjectWith:with:)`](nsincrementalstore/newvalue(forrelationship_forobjectwith_with_)~81bd4d.md)
- [`obtainPermanentIDs(for:)`](nsincrementalstore/obtainpermanentids(for_)~8dca15.md)

You can also optionally override the following methods:

- [`identifierForNewStore(at:)`](nsincrementalstore/identifierfornewstore(at_)~cf3360.md)
- [`managedObjectContextDidRegisterObjects(with:)`](nsincrementalstore/managedobjectcontextdidregisterobjects(with_)~322ecb.md)
- [`managedObjectContextDidUnregisterObjects(with:)`](nsincrementalstore/managedobjectcontextdidunregisterobjects(with_)~6a561a.md)

There is no need to override the methods that you must otherwise override for a subclass of [`NSPersistentStore`](nspersistentstore.md).

#### Methods that Should Not Be Overridden

In a subclass of `NSIncrementalStore`, you should not override the following methods:

- [`newObjectID(for:referenceObject:)`](nsincrementalstore/newobjectid(for_referenceobject_)~60f369.md)
- [`referenceObject(for:)`](nsincrementalstore/referenceobject(for_)~d6a876.md)

## Topics

### Manipulating Managed Objects

- [`execute(_:with:)`](nsincrementalstore/execute(__with_)~60ab59.md) — Returns a value as appropriate for the given request, or nil if the request cannot be completed.
- [`newValuesForObject(with:with:)`](nsincrementalstore/newvaluesforobject(with_with_)~35e684.md) — Returns an incremental store node encapsulating the persistent external values of the object with a given object ID.
- [`newValue(forRelationship:forObjectWith:with:)`](nsincrementalstore/newvalue(forrelationship_forobjectwith_with_)~81bd4d.md) — Returns the relationship for the given relationship of the object with a given object ID.
- [`obtainPermanentIDs(for:)`](nsincrementalstore/obtainpermanentids(for_)~8dca15.md) — Returns an array containing the object IDs for a given array of newly-inserted objects.
- [`newObjectID(for:referenceObject:)`](nsincrementalstore/newobjectid(for_referenceobject_)~60f369.md) — Returns a new object ID that uses given data as the key.
- [`referenceObject(for:)`](nsincrementalstore/referenceobject(for_)~d6a876.md) — Returns the reference data used to construct a given object ID.

### Responding to Context Changes

- [`managedObjectContextDidRegisterObjects(with:)`](nsincrementalstore/managedobjectcontextdidregisterobjects(with_)~322ecb.md) — Indicates that objects identified by a given array of object IDs are in use in a managed object context.
- [`managedObjectContextDidUnregisterObjects(with:)`](nsincrementalstore/managedobjectcontextdidunregisterobjects(with_)~6a561a.md) — Indicates that objects identified by a given array of object IDs are no longer being used by a managed object context.

### Accessing Metadata

- [`identifierForNewStore(at:)`](nsincrementalstore/identifierfornewstore(at_)~cf3360.md) — Returns the identifier for the store at a given URL.
- [`loadMetadata()`](nsincrementalstore/loadmetadata().md) — Loads the metadata for the store.

## Relationships

### Inherits From

- [`NSPersistentStore`](nspersistentstore.md) — The abstract base class for all Core Data persistent stores.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Store Coordination

- [`NSPersistentStoreCoordinator`](nspersistentstorecoordinator.md) — An object that enables an app’s contexts and the underlying persistent stores to work together.
- [`NSPersistentStore`](nspersistentstore.md) — The abstract base class for all Core Data persistent stores.
- [`NSPersistentStoreDescription`](nspersistentstoredescription.md) — A description object used to create and load a persistent store.
- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.
- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.
- [`NSPersistentStoreAsynchronousResult`](nspersistentstoreasynchronousresult.md) — A concrete class used to represent the results of an asynchronous request.
- [`NSSaveChangesRequest`](nssavechangesrequest.md) — An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.
- [`NSAtomicStore`](nsatomicstore.md) — An abstract superclass that you subclass to create a Core Data atomic store.
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
