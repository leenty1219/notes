---
title: "NSRelationshipDescription"
path: /documentation/coredata/nsrelationshipdescription
url: https://developer.apple.com/documentation/coredata/nsrelationshipdescription
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSRelationshipDescription

*Class*

A description of a relationship between two entities.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSRelationshipDescription
```

## Overview

[`NSRelationshipDescription`](nsrelationshipdescription.md) provides additional attributes that are specific to modeling a relationship between two entities. For the common attributes of all property types, see [`NSPropertyDescription`](nspropertydescription.md).

For example, use this class to define a relationship’s *cardinality* — the number of managed objects the relationship can reference.

- For a to-one relationship, set [`maxCount`](nsrelationshipdescription/maxcount.md) to `1`.
- For a to-many relationship, set [`maxCount`](nsrelationshipdescription/maxcount.md) to a number greater than `1` to impose an upper limit; otherwise, use `0` to allow an unlimited number of referenced objects.

At runtime, you can modify a relationship description until you associate its owning managed object model with a persistent store coordinator.  If you attempt to modify the model after you associate it, Core Data throws an exception. To modify a model that’s in use, create and modify a copy and then discard any objects that belong to the original model.

## Topics

### Configuring the Destination

- [`inverseRelationship`](nsrelationshipdescription/inverserelationship.md) — The relationship that represents the inverse of the current relationship.
- [`destinationEntity`](nsrelationshipdescription/destinationentity.md) — The type of object the relationship contains.
- [`isOrdered`](nsrelationshipdescription/isordered.md) — A Boolean value that determines whether the relationship preserves the order of the referenced managed objects.

### Configuring Cardinality

- [`isToMany`](nsrelationshipdescription/istomany.md) — Returns a Boolean value that indicates whether the relationship can contain many managed objects.
- [`minCount`](nsrelationshipdescription/mincount.md) — The minimum number of managed objects the relationship can reference.
- [`maxCount`](nsrelationshipdescription/maxcount.md) — The maximum number of managed objects the relationship can reference.

### Configuring Delete Behavior

- [`deleteRule`](nsrelationshipdescription/deleterule.md) — The rule to apply when you delete the relationship’s owning managed object.
- [`NSDeleteRule`](nsdeleterule.md) — Constants that determine what happens when you delete a relationship’s owning managed object.

### Getting Version Data

- [`versionHash`](nsrelationshipdescription/versionhash.md) — The relationship’s unique identity.

## Relationships

### Inherits From

- [`NSPropertyDescription`](nspropertydescription.md) — A description of a single property belonging to an entity.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Standard attributes

- [`NSPropertyDescription`](nspropertydescription.md) — A description of a single property belonging to an entity.
- [`NSAttributeDescription`](nsattributedescription.md) — A description of a single attribute belonging to an entity.
- [`NSAttributeType`](nsattributetype.md) — The types of attribute that Core Data supports.
