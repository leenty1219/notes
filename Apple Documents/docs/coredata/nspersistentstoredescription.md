---
title: "NSPersistentStoreDescription"
path: /documentation/coredata/nspersistentstoredescription
url: https://developer.apple.com/documentation/coredata/nspersistentstoredescription
kind: class
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# NSPersistentStoreDescription

*Class*

A description object used to create and load a persistent store.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class NSPersistentStoreDescription
```

## Mentioned in

- [Setting Up Core Data with CloudKit](setting-up-core-data-with-cloudkit.md)

## Topics

### Creating a Persistent Store Description

- [`init(url:)`](nspersistentstoredescription/init(url_)-ko0l~af2d87.md) — Initializes the receiver with a URL for the store.

### Configuring a Persistent Store Description

- [`url`](nspersistentstoredescription/url.md) — The URL that the store will use for its location.
- [`configuration`](nspersistentstoredescription/configuration.md) — The name of the configuration used by this store.
- [`timeout`](nspersistentstoredescription/timeout.md) — The connection timeout for the associated store.
- [`type`](nspersistentstoredescription/type.md) — The type of store this description represents.
- [`isReadOnly`](nspersistentstoredescription/isreadonly.md) — A flag that indicates whether this store will be read-only.
- [`shouldAddStoreAsynchronously`](nspersistentstoredescription/shouldaddstoreasynchronously.md) — A flag that determines whether the store is added asynchronously.
- [`shouldInferMappingModelAutomatically`](nspersistentstoredescription/shouldinfermappingmodelautomatically.md) — A flag indicating whether a mapping model should be created automatically.
- [`shouldMigrateStoreAutomatically`](nspersistentstoredescription/shouldmigratestoreautomatically.md) — A flag indicating whether the associated persistent store should be migrated automatically.
- [`setOption(_:forKey:)`](nspersistentstoredescription/setoption(__forkey_)~241e27.md) — Sets an option on the store.
- [`setValue(_:forPragmaNamed:)`](nspersistentstoredescription/setvalue(__forpragmanamed_)~3f2622.md) — Allows you to set pragmas for the SQLite store.

### Accessing the Configuration Options

- [`options`](nspersistentstoredescription/options.md) — A dictionary representation of the options set on the associated persistent store.
- [`sqlitePragmas`](nspersistentstoredescription/sqlitepragmas.md) — The SQLite pragmas set for the associated persistent store. (read-only)

### Syncing to CloudKit

- [`cloudKitContainerOptions`](nspersistentstoredescription/cloudkitcontaineroptions.md) — Options that customize how this store description aligns with a CloudKit database.

### Initializers

- [`init(URL:)`](nspersistentstoredescription/init(url_)-3snc6~b4ed93.md)
- [`init(URL:)`](nspersistentstoredescription/init(url_)-58ysp~73d1ad.md)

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

### Store Coordination

- [`NSPersistentStoreCoordinator`](nspersistentstorecoordinator.md) — An object that enables an app’s contexts and the underlying persistent stores to work together.
- [`NSPersistentStore`](nspersistentstore.md) — The abstract base class for all Core Data persistent stores.
- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.
- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.
- [`NSPersistentStoreAsynchronousResult`](nspersistentstoreasynchronousresult.md) — A concrete class used to represent the results of an asynchronous request.
- [`NSSaveChangesRequest`](nssavechangesrequest.md) — An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.
- [`NSAtomicStore`](nsatomicstore.md) — An abstract superclass that you subclass to create a Core Data atomic store.
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStore`](nsincrementalstore.md) — An abstract superclass defining the API through which Core Data communicates with a store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
