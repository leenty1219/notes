---
title: "NSEntityMapping"
path: /documentation/coredata/nsentitymapping
url: https://developer.apple.com/documentation/coredata/nsentitymapping
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSEntityMapping

*Class*

A mapping instance that specifies how to map an entity from a source to a destination managed object model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSEntityMapping
```

## Topics

### Managing Source Information

- [`sourceEntityName`](nsentitymapping/sourceentityname.md) — The source entity name for the entity mapping.
- [`sourceEntityVersionHash`](nsentitymapping/sourceentityversionhash.md) — The version hash of the source entity for the entity mapping.
- [`sourceExpression`](nsentitymapping/sourceexpression.md) — The source expression for the entity mapping.

### Managing Destination Information

- [`destinationEntityName`](nsentitymapping/destinationentityname.md) — The destination entity name for the entity mapping.
- [`destinationEntityVersionHash`](nsentitymapping/destinationentityversionhash.md) — The version hash for the destination entity for the entity mapping.

### Managing Mapping Information

- [`name`](nsentitymapping/name.md) — The name of the entity mapping.
- [`mappingType`](nsentitymapping/mappingtype.md) — The mapping type for the entity mapping.
- [`entityMigrationPolicyClassName`](nsentitymapping/entitymigrationpolicyclassname.md) — The class name of the migration policy for the entity mapping.
- [`attributeMappings`](nsentitymapping/attributemappings.md) — The array of attribute mappings for the entity mapping.
- [`relationshipMappings`](nsentitymapping/relationshipmappings.md) — The array of relationship mappings for the entity mapping.
- [`userInfo`](nsentitymapping/userinfo.md) — The user info dictionary for the entity mapping.

### Constants

- [`NSEntityMappingType.undefinedEntityMappingType`](nsentitymappingtype/undefinedentitymappingtype.md) — Specifies that the developer handles destination instance creation.
- [`NSEntityMappingType.customEntityMappingType`](nsentitymappingtype/customentitymappingtype.md) — Specifies a custom mapping.
- [`NSEntityMappingType.addEntityMappingType`](nsentitymappingtype/addentitymappingtype.md) — Specifies that this is a new entity in the destination model.
- [`NSEntityMappingType.removeEntityMappingType`](nsentitymappingtype/removeentitymappingtype.md) — Specifies that this entity is not present in the destination model.
- [`NSEntityMappingType.copyEntityMappingType`](nsentitymappingtype/copyentitymappingtype.md) — Specifies that source instances are migrated as-is.
- [`NSEntityMappingType.transformEntityMappingType`](nsentitymappingtype/transformentitymappingtype.md) — Specifies that entity exists in source and destination and is mapped.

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
- [`NSMappingModel`](nsmappingmodel.md) — A model instance that specifies how to map a model from a source to a destination managed object model.
- [`NSEntityMigrationPolicy`](nsentitymigrationpolicy.md) — A policy instance that customizes the migration process for an entity mapping.
- [`NSEntityMappingType`](nsentitymappingtype.md) — The types for mapping an entity between a source model and a destination model.
- [`NSPropertyMapping`](nspropertymapping.md) — A mapping instance that specifies in a model how to map from a property in a source entity to a property in a destination entity.
