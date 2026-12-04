---
title: "NSEntityMigrationPolicy"
path: /documentation/coredata/nsentitymigrationpolicy
url: https://developer.apple.com/documentation/coredata/nsentitymigrationpolicy
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSEntityMigrationPolicy

*Class*

A policy instance that customizes the migration process for an entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSEntityMigrationPolicy
```

## Overview

You set the policy for an entity mapping by passing the name of the migration policy class as the argument to [`entityMigrationPolicyClassName`](nsentitymapping/entitymigrationpolicyclassname.md). Typically, you specify the name in the Xcode mapping model editor.

## Topics

### Customizing Stages of the Mapping Life Cycle

- [`begin(_:with:)`](nsentitymigrationpolicy/begin(__with_)~bd21c3.md) — Sets up state information before the start of a given entity mapping.
- [`createDestinationInstances(forSource:in:manager:)`](nsentitymigrationpolicy/createdestinationinstances(forsource_in_manager_)~caf07a.md) — Creates the destination instance(s) for a given source instance.
- [`endInstanceCreation(forMapping:manager:)`](nsentitymigrationpolicy/endinstancecreation(formapping_manager_)~5ceb06.md) — Indicates the end of the instance creation stage for the specified entity mapping, and the precursor to the next migration stage.
- [`createRelationships(forDestination:in:manager:)`](nsentitymigrationpolicy/createrelationships(fordestination_in_manager_)~f5b4d1.md) — Constructs the relationships between the newly-created destination instances.
- [`endRelationshipCreation(forMapping:manager:)`](nsentitymigrationpolicy/endrelationshipcreation(formapping_manager_)~a34c7e.md) — Indicates the end of the relationship creation stage for the specified entity mapping.
- [`performCustomValidation(forMapping:manager:)`](nsentitymigrationpolicy/performcustomvalidation(formapping_manager_)~4d6b21.md) — Provides the option to perform custom validation on migrated objects during the validation stage of the entity migration policy.
- [`end(_:manager:)`](nsentitymigrationpolicy/end(__manager_)~f9b0aa.md) — Performs cleanup at the end of the migration, from any phase of the mapping.

### Constants

- [`NSMigrationManagerKey`](nsmigrationmanagerkey.md) — Key for the migration manager.
- [`NSMigrationSourceObjectKey`](nsmigrationsourceobjectkey.md) — Key for the source object.
- [`NSMigrationDestinationObjectKey`](nsmigrationdestinationobjectkey.md) — Key for the destination object.
- [`NSMigrationEntityMappingKey`](nsmigrationentitymappingkey.md) — Key for the entity mapping object.
- [`NSMigrationPropertyMappingKey`](nsmigrationpropertymappingkey.md) — Key for the property mapping object.
- [`NSMigrationEntityPolicyKey`](nsmigrationentitypolicykey.md) — Key for the entity migration policy object.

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
- [`NSEntityMappingType`](nsentitymappingtype.md) — The types for mapping an entity between a source model and a destination model.
- [`NSPropertyMapping`](nspropertymapping.md) — A mapping instance that specifies in a model how to map from a property in a source entity to a property in a destination entity.
