---
title: "NSAtomicStore"
path: /documentation/coredata/nsatomicstore
url: https://developer.apple.com/documentation/coredata/nsatomicstore
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSAtomicStore

*Class*

An abstract superclass that you subclass to create a Core Data atomic store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSAtomicStore
```

## Overview

Use an atomic store to handle data sets that can be expressed in memory. The atomic store API favors simplicity over performance.

This class provides default implementations of some utility methods. Create a custom atomic store subclass when you have a custom file format that you want to integrate with a Core Data app. When you create a subclass, override the following [`NSAtomicStore`](nsatomicstore.md) methods:

- [`load()`](nsatomicstore/load().md)
- [`newCacheNode(for:)`](nsatomicstore/newcachenode(for_)~011a3c.md)
- [`newReferenceObject(for:)`](nsatomicstore/newreferenceobject(for_)~639532.md)
- [`save()`](nsatomicstore/save().md)
- [`updateCacheNode(_:from:)`](nsatomicstore/updatecachenode(__from_)~62998a.md)

Also override the following properties and methods of [`NSPersistentStore`](nspersistentstore.md), from which the atomic store class inherits:

- [`type`](nspersistentstore/type.md)
- [`identifier`](nspersistentstore/identifier.md)
- [`metadata`](nspersistentstore/metadata.md)
- [`metadataForPersistentStore(with:)`](nspersistentstore/metadataforpersistentstore(with_)~483f78.md)
- [`setMetadata(_:forPersistentStoreAt:)`](nspersistentstore/setmetadata(__forpersistentstoreat_)~b5142a.md)

`NSAtomicStore` provides a default dictionary of metadata. This dictionary contains the store type and identifier ([`NSStoreTypeKey`](nsstoretypekey.md) and [`NSStoreUUIDKey`](nsstoreuuidkey.md)) as well as store versioning information. Subclasses must ensure that the metadata is saved along with the store data.

## Topics

### Initializing a Store

- [`init(persistentStoreCoordinator:configurationName:at:options:)`](nsatomicstore/init(persistentstorecoordinator_configurationname_at_options_)~198b78.md) — Creates an atomic store at the specified location.

### Loading a Store

- [`load()`](nsatomicstore/load().md) — Loads the cache nodes for the receiver.
- [`objectID(for:withReferenceObject:)`](nsatomicstore/objectid(for_withreferenceobject_)~497d36.md) — Returns a managed object ID from the reference data for a specified entity.
- [`addCacheNodes(_:)`](nsatomicstore/addcachenodes(__)~dd711e.md) — Registers a set of cache nodes with the receiver.

### Updating Cache Nodes

- [`newCacheNode(for:)`](nsatomicstore/newcachenode(for_)~011a3c.md) — Returns a new cache node for a given managed object.
- [`newReferenceObject(for:)`](nsatomicstore/newreferenceobject(for_)~639532.md) — Returns a new reference object for a given managed object.
- [`updateCacheNode(_:from:)`](nsatomicstore/updatecachenode(__from_)~62998a.md) — Updates the given cache node using the values in a given managed object.
- [`willRemoveCacheNodes(_:)`](nsatomicstore/willremovecachenodes(__)~512781.md) — Method invoked before the store removes the given collection of cache nodes.

### Saving a Store

- [`save()`](nsatomicstore/save().md) — Saves the cache nodes.

### Utility Methods

- [`cacheNodes()`](nsatomicstore/cachenodes().md) — Returns the set of cache nodes registered with the receiver.
- [`cacheNode(for:)`](nsatomicstore/cachenode(for_)~72c837.md) — Returns the cache node for a given managed object ID.
- [`referenceObject(for:)`](nsatomicstore/referenceobject(for_)~d6a876.md) — Returns the reference object for a given managed object ID.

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
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStore`](nsincrementalstore.md) — An abstract superclass defining the API through which Core Data communicates with a store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
