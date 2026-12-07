---
title: "NSPropertyDescription"
path: /documentation/coredata/nspropertydescription
url: https://developer.apple.com/documentation/coredata/nspropertydescription
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPropertyDescription

*Class*

A description of a single property belonging to an entity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSPropertyDescription
```

## Overview

A property describes a single value within an object managed by the Core Data Framework. There are different types of property, each represented by a subclass which encapsulates the specific property behavior—see [`NSAttributeDescription`](nsattributedescription.md), [`NSRelationshipDescription`](nsrelationshipdescription.md), and [`NSFetchedPropertyDescription`](nsfetchedpropertydescription.md).

Note that a property name cannot be the same as any no-parameter method name of `NSObject` or `NSManagedObject`. For example, you cannot give a property the name “description”. There are hundreds of methods on `NSObject` which may conflict with property names—and this list can grow without warning from frameworks or other libraries. You should avoid very general words (like “font”, and “color”) and words or phrases which overlap with Cocoa paradigms (such as “isEditing” and “objectSpecifier”).

Properties—relationships as well as attributes—may be transient. A managed object context knows about transient properties and tracks changes made to them. Transient properties are ignored by the persistent store, and not just during saves: you cannot fetch using a predicate based on transients (although you can use transient properties to filter in memory yourself).

### Editing Property Descriptions

Property descriptions are editable until they are used by an object graph manager (such as a persistent store coordinator). This allows you to create or modify them dynamically. However, once a description is used (when the managed object model to which it belongs is associated with a persistent store coordinator), it *must not* (indeed cannot) be changed. This is enforced at runtime: any attempt to mutate a model or any of its sub-objects after the model is associated with a persistent store coordinator causes an exception to be thrown. If you need to modify a model that is in use, create a copy, modify the copy, and then discard the objects with the old model.

## Topics

### Accessing Features of a Property

- [`entity`](nspropertydescription/entity.md) — The entity description of the receiver.
- [`isIndexed`](nspropertydescription/isindexed.md) — A Boolean value that indicates whether the receiver should be indexed for searching. *(deprecated)*
- [`isOptional`](nspropertydescription/isoptional.md) — A Boolean value that indicates whether the receiver is optional.
- [`isTransient`](nspropertydescription/istransient.md) — A Boolean value that indicates whether the receiver is transient.
- [`name`](nspropertydescription/name.md) — The name of the receiver.
- [`userInfo`](nspropertydescription/userinfo.md) — The user info dictionary of the receiver.

### Supporting Validation

- [`validationPredicates`](nspropertydescription/validationpredicates.md) — The validation predicates of the receiver.
- [`validationWarnings`](nspropertydescription/validationwarnings.md) — The error strings associated with the receiver’s validation predicates.
- [`setValidationPredicates(_:withValidationWarnings:)`](nspropertydescription/setvalidationpredicates(__withvalidationwarnings_)~d55ede.md) — Sets the validation predicates and warnings of the receiver.

### Supporting Versioning

- [`versionHash`](nspropertydescription/versionhash.md) — The version hash for the receiver.
- [`versionHashModifier`](nspropertydescription/versionhashmodifier.md) — The version hash modifier for the receiver.
- [`renamingIdentifier`](nspropertydescription/renamingidentifier.md) — The renaming identifier for the receiver.

### Specifying Spotlight Support

- [`isIndexedBySpotlight`](nspropertydescription/isindexedbyspotlight.md) — A Boolean value that indicates whether Core Data adds the property’s value to the Core Spotlight index.
- [`isStoredInExternalRecord`](nspropertydescription/isstoredinexternalrecord.md) — A Boolean value that indicates whether to write the property’s data in an external record file that corresponds to the managed object. *(deprecated)*

### Initializers

- [`init(coder:)`](nspropertydescription/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSAttributeDescription`](nsattributedescription.md) — A description of a single attribute belonging to an entity.
- [`NSExpressionDescription`](nsexpressiondescription.md) — An object that describes an expression to include with a fetch request.
- [`NSFetchedPropertyDescription`](nsfetchedpropertydescription.md) — A description object used to define which properties are fetched from Core Data.
- [`NSRelationshipDescription`](nsrelationshipdescription.md) — A description of a relationship between two entities.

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

- [`NSAttributeDescription`](nsattributedescription.md) — A description of a single attribute belonging to an entity.
- [`NSAttributeType`](nsattributetype.md) — The types of attribute that Core Data supports.
- [`NSRelationshipDescription`](nsrelationshipdescription.md) — A description of a relationship between two entities.
