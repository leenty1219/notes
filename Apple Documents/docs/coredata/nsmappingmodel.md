---
title: "NSMappingModel"
path: /documentation/coredata/nsmappingmodel
url: https://developer.apple.com/documentation/coredata/nsmappingmodel
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMappingModel

*Class*

A model instance that specifies how to map a model from a source to a destination managed object model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSMappingModel
```

## Topics

### Creating a Mapping

- [`init(from:forSourceModel:destinationModel:)`](nsmappingmodel/init(from_forsourcemodel_destinationmodel_)~b8ee8d.md) — Returns the mapping model that will translate data from the source to the destination model.
- [`inferredMappingModel(forSourceModel:destinationModel:)`](nsmappingmodel/inferredmappingmodel(forsourcemodel_destinationmodel_)~75c109.md) — Returns a newly created mapping model that will migrate data from the source to the destination model.
- [`init(contentsOf:)`](nsmappingmodel/init(contentsof_)~d53f41.md) — Returns a mapping model initialized from a given URL.

### Managing Entity Mappings

- [`entityMappings`](nsmappingmodel/entitymappings.md) — The entity mappings for the mapping model.
- [`entityMappingsByName`](nsmappingmodel/entitymappingsbyname.md) — The entity mappings for the mapping model, keyed by name.

### Initializers

- [`init(contentsOfURL:)`](nsmappingmodel/init(contentsofurl_)~9663fe.md)
- [`init(fromBundles:forSourceModel:destinationModel:)`](nsmappingmodel/init(frombundles_forsourcemodel_destinationmodel_)~26e850.md)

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

- [`NSMigrationManager`](nsmigrationmanager.md) — A migration manager instance that performs a migration of data from one persistent store to another using a given mapping model.
- [`NSEntityMapping`](nsentitymapping.md) — A mapping instance that specifies how to map an entity from a source to a destination managed object model.
- [`NSEntityMigrationPolicy`](nsentitymigrationpolicy.md) — A policy instance that customizes the migration process for an entity mapping.
- [`NSEntityMappingType`](nsentitymappingtype.md) — The types for mapping an entity between a source model and a destination model.
- [`NSPropertyMapping`](nspropertymapping.md) — A mapping instance that specifies in a model how to map from a property in a source entity to a property in a destination entity.
