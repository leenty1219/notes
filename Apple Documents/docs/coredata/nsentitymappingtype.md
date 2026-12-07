---
title: "NSEntityMappingType"
path: /documentation/coredata/nsentitymappingtype
url: https://developer.apple.com/documentation/coredata/nsentitymappingtype
kind: enum
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSEntityMappingType

*Enumeration*

The types for mapping an entity between a source model and a destination model.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum NSEntityMappingType
```

## Topics

### Enumeration Cases

- [`NSEntityMappingType.addEntityMappingType`](nsentitymappingtype/addentitymappingtype.md) — Specifies that this is a new entity in the destination model.
- [`NSEntityMappingType.copyEntityMappingType`](nsentitymappingtype/copyentitymappingtype.md) — Specifies that source instances are migrated as-is.
- [`NSEntityMappingType.customEntityMappingType`](nsentitymappingtype/customentitymappingtype.md) — Specifies a custom mapping.
- [`NSEntityMappingType.removeEntityMappingType`](nsentitymappingtype/removeentitymappingtype.md) — Specifies that this entity is not present in the destination model.
- [`NSEntityMappingType.transformEntityMappingType`](nsentitymappingtype/transformentitymappingtype.md) — Specifies that entity exists in source and destination and is mapped.
- [`NSEntityMappingType.undefinedEntityMappingType`](nsentitymappingtype/undefinedentitymappingtype.md) — Specifies that the developer handles destination instance creation.

### Initializers

- [`init(rawValue:)`](nsentitymappingtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Entity Mapping

- [`NSMigrationManager`](nsmigrationmanager.md) — A migration manager instance that performs a migration of data from one persistent store to another using a given mapping model.
- [`NSMappingModel`](nsmappingmodel.md) — A model instance that specifies how to map a model from a source to a destination managed object model.
- [`NSEntityMapping`](nsentitymapping.md) — A mapping instance that specifies how to map an entity from a source to a destination managed object model.
- [`NSEntityMigrationPolicy`](nsentitymigrationpolicy.md) — A policy instance that customizes the migration process for an entity mapping.
- [`NSPropertyMapping`](nspropertymapping.md) — A mapping instance that specifies in a model how to map from a property in a source entity to a property in a destination entity.
