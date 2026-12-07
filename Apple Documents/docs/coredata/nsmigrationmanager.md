---
title: "NSMigrationManager"
path: /documentation/coredata/nsmigrationmanager
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMigrationManager

*Class*

A migration manager instance that performs a migration of data from one persistent store to another using a given mapping model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSMigrationManager
```

## Topics

### Creating a Migration Manager

- [`init(sourceModel:destinationModel:)`](nsmigrationmanager/init(sourcemodel_destinationmodel_)~20c6a4.md) — Initializes a migration manager instance with given source and destination models.

### Getting the Manager’s Configuration

- [`destinationContext`](nsmigrationmanager/destinationcontext.md) — The managed object context the migration manager uses for writing the destination persistent store.
- [`destinationModel`](nsmigrationmanager/destinationmodel.md) — The destination model for the migration manager.
- [`mappingModel`](nsmigrationmanager/mappingmodel.md) — The mapping model for the migration manager.
- [`sourceContext`](nsmigrationmanager/sourcecontext.md) — The managed object context the migration manager uses for reading the source persistent store.
- [`sourceModel`](nsmigrationmanager/sourcemodel.md) — The source model for the migration manager.
- [`destinationEntity(for:)`](nsmigrationmanager/destinationentity(for_)~82bbc9.md) — Returns the entity description for the destination entity of a given entity mapping.
- [`sourceEntity(for:)`](nsmigrationmanager/sourceentity(for_)~cc43bc.md) — Returns the entity description for the source entity of a given entity mapping.

### Customizing the Manager

- [`userInfo`](nsmigrationmanager/userinfo.md) — The user info for the migration manager.
- [`usesStoreSpecificMigrationManager`](nsmigrationmanager/usesstorespecificmigrationmanager.md) — A Boolean value that indicates whether the migration manager tries to use a store specific migration manager to perform the  migration.

### Managing Sources and Destinations

- [`associate(sourceInstance:withDestinationInstance:for:)`](nsmigrationmanager/associate(sourceinstance_withdestinationinstance_for_)~583954.md) — Associates a given source managed object instance with an array of destination instances for a given property mapping.
- [`destinationInstances(forEntityMappingName:sourceInstances:)`](nsmigrationmanager/destinationinstances(forentitymappingname_sourceinstances_)~ca7a54.md) — Returns the managed object instances created in the destination store for the named entity mapping for the given array of source instances.
- [`sourceInstances(forEntityMappingName:destinationInstances:)`](nsmigrationmanager/sourceinstances(forentitymappingname_destinationinstances_)~7ccddc.md) — Returns the managed object instances in the source store used to create the given destination instances for the passed in property mapping.

### Performing a Migration

- [`migrateStore(from:type:options:mapping:to:type:options:)`](nsmigrationmanager/migratestore(from_type_options_mapping_to_type_options_)~127863.md) — Migrates the source store to the destination using the specified mapping model.
- [`migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)`](nsmigrationmanager/migratestore(from_sourcetype_options_with_todestinationurl_destinationtype_destinationoptions_)~59ac76.md) — Migrates the store at a given source URL to the store at a given destination URL, performing all of the mappings specified in a given mapping model. *(deprecated)*

### Monitoring a Migration’s Progress

- [`migrationProgress`](nsmigrationmanager/migrationprogress.md) — A number between `0` and `1` that indicates the proportion of completeness of the migration.
- [`currentEntityMapping`](nsmigrationmanager/currententitymapping.md) — The entity mapping currently being processed.

### Aborting a Migration

- [`cancelMigrationWithError(_:)`](nsmigrationmanager/cancelmigrationwitherror(__)~ee7a11.md) — Cancels the migration with a given error.
- [`reset()`](nsmigrationmanager/reset().md) — Resets the association tables for the migration.

### Deprecated

- [Deprecated Symbols](nsmigrationmanager-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Entity Mapping

- [`NSMappingModel`](nsmappingmodel.md) — A model instance that specifies how to map a model from a source to a destination managed object model.
- [`NSEntityMapping`](nsentitymapping.md) — A mapping instance that specifies how to map an entity from a source to a destination managed object model.
- [`NSEntityMigrationPolicy`](nsentitymigrationpolicy.md) — A policy instance that customizes the migration process for an entity mapping.
- [`NSEntityMappingType`](nsentitymappingtype.md) — The types for mapping an entity between a source model and a destination model.
- [`NSPropertyMapping`](nspropertymapping.md) — A mapping instance that specifies in a model how to map from a property in a source entity to a property in a destination entity.
