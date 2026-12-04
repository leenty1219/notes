---
title: "NSPersistentStoreRequest"
path: /documentation/coredata/nspersistentstorerequest
url: https://developer.apple.com/documentation/coredata/nspersistentstorerequest
kind: class
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPersistentStoreRequest

*Class*

Criteria used to retrieve data from or save data to a persistent store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSPersistentStoreRequest
```

## Topics

### Configuring a Request

- [`affectedStores`](nspersistentstorerequest/affectedstores.md) — The stores the request should be sent to.
- [`requestType`](nspersistentstorerequest/requesttype.md) — The type of the fetch request.
- [`NSPersistentStoreRequestType`](nspersistentstorerequesttype.md) — Constants that specify the types of fetch requests.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSAsynchronousFetchRequest`](nsasynchronousfetchrequest.md) — A fetch request that retrieves results asynchronously and supports progress notification.
- [`NSBatchDeleteRequest`](nsbatchdeleterequest.md) — A request that deletes objects in the SQLite persistent store without loading them into memory.
- [`NSBatchInsertRequest`](nsbatchinsertrequest.md) — A request to insert a batch of data in a persistent store.
- [`NSBatchUpdateRequest`](nsbatchupdaterequest.md) — A request to Core Data to do a batch update of data in a persistent store without loading any data into memory.
- [`NSFetchRequest`](nsfetchrequest.md) — A description of search criteria used to retrieve data from a persistent store.
- [`NSPersistentCloudKitContainerEventRequest`](nspersistentcloudkitcontainereventrequest.md) — A request to fetch setup, import, or export events in a persistent CloudKit container.
- [`NSPersistentHistoryChangeRequest`](nspersistenthistorychangerequest.md) — A request to fetch or purge persistent history.
- [`NSSaveChangesRequest`](nssavechangesrequest.md) — An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.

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
- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.
- [`NSPersistentStoreAsynchronousResult`](nspersistentstoreasynchronousresult.md) — A concrete class used to represent the results of an asynchronous request.
- [`NSSaveChangesRequest`](nssavechangesrequest.md) — An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.
- [`NSAtomicStore`](nsatomicstore.md) — An abstract superclass that you subclass to create a Core Data atomic store.
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStore`](nsincrementalstore.md) — An abstract superclass defining the API through which Core Data communicates with a store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
