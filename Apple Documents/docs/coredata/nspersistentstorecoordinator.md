---
title: "NSPersistentStoreCoordinator"
path: /documentation/coredata/nspersistentstorecoordinator
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPersistentStoreCoordinator

*Class*

An object that enables an app’s contexts and the underlying persistent stores to work together.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSPersistentStoreCoordinator
```

## Mentioned in

- [Setting up a Core Data stack manually](setting-up-a-core-data-stack-manually.md)
- [Setting up a Core Data stack](setting-up-a-core-data-stack.md)

## Overview

A managed object context uses a coordinator to facilitate the persistence of its entities in the coordinator’s registered stores. A context can’t function without a coordinator because it relies on the coordinator’s access to the managed object model. The coordinator presents its registered stores as an aggregate, allowing a context to operate on the union of those stores instead of on each individually. A coordinator performs its work on a private queue and executes that work serially. You can use multiple coordinators if the work requires separate queues.

Use a coordinator to add or remove persistent stores, change the type or location on-disk of those stores, query the metadata of a specific store, defer a store’s migrations, determine whether two objects originate from the same store, and so on.

## Topics

### Creating a persistent store coordinator

- [`init(managedObjectModel:)`](nspersistentstorecoordinator/init(managedobjectmodel_)~177e5a.md) — Creates a persistent store coordinator with the specified managed object model.
- [Store options](store-options.md) — The options keys that configure the behavior and characteristics of a persistent store.
- [Migration options](migration-options.md) — The options keys that configure the migration behavior of a persistent store.
- [Store versions](store-versions.md) — The metadata keys you use when comparing store versions.

### Managing configuration

- [`name`](nspersistentstorecoordinator/name.md) — The coordinator’s name.
- [`managedObjectModel`](nspersistentstorecoordinator/managedobjectmodel.md) — The coordinator’s managed object model.
- [`persistentStores`](nspersistentstorecoordinator/persistentstores.md) — The coordinator’s persistent stores.

### Registering store types

- [`registerStoreClass(_:type:)`](nspersistentstorecoordinator/registerstoreclass(__type_)~b85b74.md) — Registers a persistent store subclass using the specified store type.
- [`registerStoreClass(_:forStoreType:)`](nspersistentstorecoordinator/registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`registeredStoreTypes`](nspersistentstorecoordinator/registeredstoretypes.md) — The coordinator’s registered store types.

### Adding or removing a store

- [`addPersistentStore(type:configuration:at:options:)`](nspersistentstorecoordinator/addpersistentstore(type_configuration_at_options_)~633fea.md) — Adds a specific type of persistent store at the provided location.
- [`addPersistentStore(ofType:configurationName:at:options:)`](nspersistentstorecoordinator/addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`addPersistentStore(with:completionHandler:)`](nspersistentstorecoordinator/addpersistentstore(with_completionhandler_)~10146a.md) — Adds a persistent store using the provided description.
- [`remove(_:)`](nspersistentstorecoordinator/remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.

### Modifying a store

- [`destroyPersistentStore(at:type:options:)`](nspersistentstorecoordinator/destroypersistentstore(at_type_options_)~323a9b.md) — Deletes a specific type of persistent store at the provided location.
- [`migratePersistentStore(_:to:options:type:)`](nspersistentstorecoordinator/migratepersistentstore(__to_options_type_)~e6429e.md) — Changes the location and, if necessary, the store type of the specified persistent store.
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)`](nspersistentstorecoordinator/replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_type_)~aee2e0.md) — Replaces one persistent store with another.
- [`destroyPersistentStore(at:ofType:options:)`](nspersistentstorecoordinator/destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](nspersistentstorecoordinator/migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](nspersistentstorecoordinator/replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*

### Managing a store’s location

- [`setURL(_:for:)`](nspersistentstorecoordinator/seturl(__for_)~4986cd.md) — Changes the location of the specified persistent store.
- [`persistentStore(for:)`](nspersistentstorecoordinator/persistentstore(for_)~367327.md) — Returns the persistent store for the specified file URL.
- [`url(for:)`](nspersistentstorecoordinator/url(for_)~e19d47.md) — Returns the location of the provided persistent store.

### Managing a store’s metadata

- [`setMetadata(_:type:at:options:)`](nspersistentstorecoordinator/setmetadata(__type_at_options_)~b0e9a4.md) — Updates the metadata of a specific type of persistent store at the provided location.
- [`metadataForPersistentStore(type:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](nspersistentstorecoordinator/setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadata(for:)`](nspersistentstorecoordinator/metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.
- [`setMetadata(_:for:)`](nspersistentstorecoordinator/setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`NSStoreTypeKey`](nsstoretypekey.md) — A key that identifies the store type.
- [`NSStoreUUIDKey`](nsstoreuuidkey.md) — A key that provides the store’s UUID.

### Deferring a store’s migrations

- [`NSPersistentStoreDeferredLightweightMigrationOptionKey`](nspersistentstoredeferredlightweightmigrationoptionkey.md) — The key for enabling deferred lightweight migrations.
- [`finishDeferredLightweightMigrationTask()`](nspersistentstorecoordinator/finishdeferredlightweightmigrationtask().md) — Executes a single pending task of a deferred lightweight migration.
- [`finishDeferredLightweightMigration()`](nspersistentstorecoordinator/finishdeferredlightweightmigration().md) — Executes all remaining tasks of a deferred lightweight migration.

### Performing tasks

- [`perform(_:)`](nspersistentstorecoordinator/perform(__)-74udx~689410.md) — Executes the provided closure asynchronously on the coordinator’s queue and awaits the result.
- [`performAndWait(_:)`](nspersistentstorecoordinator/performandwait(__)-15ude~c0f27a.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish.
- [`perform(_:)`](nspersistentstorecoordinator/perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](nspersistentstorecoordinator/performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
- [`execute(_:with:)`](nspersistentstorecoordinator/execute(__with_)~60ab59.md) — Executes the specified request on each of the coordinator’s persistent stores.

### Maintaining a record of changes

- [`NSPersistentHistoryTrackingKey`](nspersistenthistorytrackingkey.md) — The key you use to enable persistent history tracking.
- [`currentPersistentHistoryToken(fromStores:)`](nspersistentstorecoordinator/currentpersistenthistorytoken(fromstores_)~b929d5.md) — Returns a single persistent history token representing all of the specified stores.

### Integrating with Spotlight

- [`NSCoreDataCoreSpotlightExporter`](nscoredatacorespotlightexporter.md) — The key you use to specify your Core Spotlight delegate.
- [`NSCoreDataCoreSpotlightDelegate`](nscoredatacorespotlightdelegate.md) — A set of methods that enable integration with Core Spotlight.
- [Spotlight record keys](spotlight-record-keys.md) — The keys for the values that exist in Spotlight’s external record files.
- [Showcase App Data in Spotlight](showcase-app-data-in-spotlight.md) — Index app data so users can find it by using Spotlight search.

### Getting individual object identifiers

- [`managedObjectID(forURIRepresentation:)`](nspersistentstorecoordinator/managedobjectid(forurirepresentation_)~904ff1.md) — Returns the object identifier for the specified URI representation.

### Responding to changes of the coordinator’s registered stores

- [`NSPersistentStoreCoordinatorStoresWillChange`](../foundation/nsnotification/name-swift.struct/nspersistentstorecoordinatorstoreswillchange.md) — A notification that posts before a coordinator changes its registered stores.
- [`NSPersistentStoreCoordinatorStoresDidChange`](../foundation/nsnotification/name-swift.struct/nspersistentstorecoordinatorstoresdidchange.md) — A notification that the coordinator posts after its registered stores change.
- [`NSPersistentStoreCoordinatorWillRemoveStore`](../foundation/nsnotification/name-swift.struct/nspersistentstorecoordinatorwillremovestore.md) — A notification that posts before a coordinator removes a store.
- [Notification keys](notification-keys.md) — The keys you use to retrieve values from a notification’s user info dictionary.

### Deprecated

- [Deprecated Symbols](nspersistentstorecoordinator-deprecated-symbols.md) — Review unsupported symbols and their replacements.

### Instance Methods

- [`managedObjectID(for:)`](nspersistentstorecoordinator/managedobjectid(for_)~131527.md)

### Structures

- [`NSPersistentStoreCoordinator.RemoteChangeMessage`](nspersistentstorecoordinator/remotechangemessage.md) — Posted when a store receives a remote change notification from another process.
- [`NSPersistentStoreCoordinator.StoresDidChangeAsyncMessage`](nspersistentstorecoordinator/storesdidchangeasyncmessage.md) — Posted when stores are added to or removed from the persistent store coordinator on a background queue.
- [`NSPersistentStoreCoordinator.StoresDidChangeMessage`](nspersistentstorecoordinator/storesdidchangemessage.md) — Posted when stores are added to or removed from the persistent store coordinator on the main queue.

### Type Methods

- [`cachedModelForPersistentStore(at:options:)`](nspersistentstorecoordinator/cachedmodelforpersistentstore(at_options_)~a9a67d.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSLocking`](../foundation/nslocking.md) — The elementary methods adopted by classes that define lock objects.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Store Coordination

- [`NSPersistentStore`](nspersistentstore.md) — The abstract base class for all Core Data persistent stores.
- [`NSPersistentStoreDescription`](nspersistentstoredescription.md) — A description object used to create and load a persistent store.
- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.
- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.
- [`NSPersistentStoreAsynchronousResult`](nspersistentstoreasynchronousresult.md) — A concrete class used to represent the results of an asynchronous request.
- [`NSSaveChangesRequest`](nssavechangesrequest.md) — An encapsulation of a collection of changes to be made by an object store in response to a save operation on a managed object context.
- [`NSAtomicStore`](nsatomicstore.md) — An abstract superclass that you subclass to create a Core Data atomic store.
- [`NSAtomicStoreCacheNode`](nsatomicstorecachenode.md) — A concrete class that you use to represent basic nodes in a Core Data atomic store.
- [`NSIncrementalStore`](nsincrementalstore.md) — An abstract superclass defining the API through which Core Data communicates with a store.
- [`NSIncrementalStoreNode`](nsincrementalstorenode.md) — A concrete class used to represent basic nodes in a Core Data incremental store.
