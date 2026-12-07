---
title: "NSPropertyMapping"
path: /documentation/coredata/nspropertymapping
url: https://developer.apple.com/documentation/coredata/nspropertymapping
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPropertyMapping

*Class*

A mapping instance that specifies in a model how to map from a property in a source entity to a property in a destination entity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSPropertyMapping
```

## Topics

### Managing Mapping Attributes

- [`name`](nspropertymapping/name.md) — The name of the property in the destination entity for the property mapping.
- [`valueExpression`](nspropertymapping/valueexpression.md) — The value expression for the property mapping.
- [`userInfo`](nspropertymapping/userinfo.md) — The user info for the property mapping.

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
- [`NSEntityMapping`](nsentitymapping.md) — A mapping instance that specifies how to map an entity from a source to a destination managed object model.
- [`NSEntityMigrationPolicy`](nsentitymigrationpolicy.md) — A policy instance that customizes the migration process for an entity mapping.
- [`NSEntityMappingType`](nsentitymappingtype.md) — The types for mapping an entity between a source model and a destination model.
