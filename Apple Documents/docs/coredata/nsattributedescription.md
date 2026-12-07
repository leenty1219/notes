---
title: "NSAttributeDescription"
path: /documentation/coredata/nsattributedescription
url: https://developer.apple.com/documentation/coredata/nsattributedescription
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributeDescription

*Class*

A description of a single attribute belonging to an entity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSAttributeDescription
```

## Overview

`NSAttributeDescription` inherits from [`NSPropertyDescription`](nspropertydescription.md), which provides most of the basic behavior. Instances of `NSAttributeDescription` are used to describe attributes, as distinct from relationships. The class adds the ability to specify the attribute type, and to specify a default value. In a managed object model, you must specify the type of all attributes—you can only use the undefined attribute type (`NSUndefinedAttributeType`) for transient attributes.

### Editing Attribute Descriptions

Attribute descriptions are editable until they are used by an object graph manager. This allows you to create or modify them dynamically. However, once a description is used (when the managed object model to which it belongs is associated with a persistent store coordinator), it *must not* (indeed cannot) be changed. This is enforced at runtime: any attempt to mutate a model or any of its sub-objects after the model is associated with a persistent store coordinator causes an exception to be thrown. If you need to modify a model that is in use, create a copy, modify the copy, and then discard the objects with the old model.

> **Note**
>
>  Default values set for attributes are retained by a managed object model, not copied. This means that attribute values do not have to implement the `NSCopying` protocol, however it also means that you should not modify any objects after they have been set as default values.

## Topics

### Managing the type

- [`attributeValueClassName`](nsattributedescription/attributevalueclassname.md) — The class name that represents the attribute’s value.
- [`type`](nsattributedescription/type.md) — The attribute’s type.
- [`NSAttributeDescription.AttributeType`](nsattributedescription/attributetype-swift.struct.md) — The types of attributes that Core Data supports.
- [`attributeType`](nsattributedescription/attributetype-swift.property.md) — The attribute’s type. *(deprecated)*
- [`NSAttributeType`](nsattributetype.md) — The types of attribute that Core Data supports.

### Configuring the behavior

- [`allowsCloudEncryption`](nsattributedescription/allowscloudencryption.md) — A Boolean value that determines whether to encrypt the attribute’s value.
- [`allowsExternalBinaryDataStorage`](nsattributedescription/allowsexternalbinarydatastorage.md) — A Boolean value that indicates whether the attribute allows external binary storage.
- [`defaultValue`](nsattributedescription/defaultvalue.md) — The default value of the attribute.
- [`preservesValueInHistoryOnDeletion`](nsattributedescription/preservesvalueinhistoryondeletion.md) — A Boolean value that indicates whether the attribute records its value in the persistent history transaction for a managed object’s deletion.
- [`valueTransformerName`](nsattributedescription/valuetransformername.md) — The name of the transformer to use for the attribute value.

### Getting version information

- [`versionHash`](nsattributedescription/versionhash.md) — The version hash for the attribute.

### Deprecated

- [Deprecated symbols](nsattributedescription-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`NSPropertyDescription`](nspropertydescription.md) — A description of a single property belonging to an entity.

### Inherited By

- [`NSCompositeAttributeDescription`](nscompositeattributedescription.md) — A description of an attribute that derives its value by composing other attributes.
- [`NSDerivedAttributeDescription`](nsderivedattributedescription.md) — A description of an attribute that derives its value by performing a calculation on a related attribute.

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
- [`NSAttributeType`](nsattributetype.md) — The types of attribute that Core Data supports.
- [`NSRelationshipDescription`](nsrelationshipdescription.md) — A description of a relationship between two entities.
