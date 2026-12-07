---
title: "NSPersistentStoreAsynchronousResult"
path: /documentation/coredata/nspersistentstoreasynchronousresult
url: https://developer.apple.com/documentation/coredata/nspersistentstoreasynchronousresult
kind: class
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPersistentStoreAsynchronousResult

*Class*

A concrete class used to represent the results of an asynchronous request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSPersistentStoreAsynchronousResult
```

## Topics

### Inspecting the Result

- [`managedObjectContext`](nspersistentstoreasynchronousresult/managedobjectcontext.md) — The managed object context for the result.
- [`operationError`](nspersistentstoreasynchronousresult/operationerror.md) — An error that contains details if the asynchronous fetch request fails.
- [`progress`](nspersistentstoreasynchronousresult/progress.md) — An object that reports progress for the asynchronous fetch request.

### Canceling the Result

- [`cancel()`](nspersistentstoreasynchronousresult/cancel().md) — Cancels the asynchronous fetch request.

### Data Types

- [`NSPersistentStoreAsynchronousFetchResultCompletionBlock`](nspersistentstoreasynchronousfetchresultcompletionblock.md) — A completion block that an asynchronous fetch request calls with a result.

## Relationships

### Inherits From

- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.

### Inherited By

- [`NSAsynchronousFetchResult`](nsasynchronousfetchresult.md) — A fetch result object that encompasses the response from an executed asynchronous fetch request.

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
- [`NSSaveChangesRequest`](nssavechangesrequest.md) — An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.
- [`NSAtomicStore`](nsatomicstore.md) — An abstract superclass that you subclass to create a Core Data atomic store.
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStore`](nsincrementalstore.md) — An abstract superclass defining the API through which Core Data communicates with a store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
