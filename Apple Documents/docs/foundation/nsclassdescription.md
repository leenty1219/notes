---
title: "NSClassDescription"
path: /documentation/foundation/nsclassdescription
url: https://developer.apple.com/documentation/foundation/nsclassdescription
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSClassDescription

*Class*

An abstract class that provides the interface for querying the relationships and properties of a class.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSClassDescription
```

## Overview

Concrete subclasses of `NSClassDescription` provide the available attributes of objects of a particular class and the relationships between that class and other classes. Defining these relationships between classes allows for more intelligent and flexible manipulation of objects with key-value coding.

It is important to note that there are no class descriptions by default. To use `NSClassDescription` objects in your code you have to implement them for your model classes. For all concrete subclasses, you must provide implementations for all instance methods of `NSClassDescription`. (`NSClassDescription` provides only the implementation for the class methods that maintain the cache of registered class descriptions.) Once created, you must register a class description with the `NSClassDescription` method [`register(_:for:)`](nsclassdescription/register(__for_)~3bb660.md).

You can use the `NSString` objects in the arrays returned by methods such as [`attributeKeys`](nsclassdescription/attributekeys.md) and [`toManyRelationshipKeys`](nsclassdescription/tomanyrelationshipkeys.md)  to access—using key-value coding—the properties of an instance of the class to which a class description object corresponds. For more about attributes and relationships, see Cocoa Fundamentals Guide. For more about key-value coding, see [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).

[`NSScriptClassDescription`](nsscriptclassdescription.md), which is used to map the relationships between scriptable classes, is the only concrete subclass of `NSClassDescription` provided as part of the Cocoa framework.

## Topics

### Working with class descriptions

- [`init(for:)`](nsclassdescription/init(for_)~a03a81.md) — Returns the class description for a given class.
- [`invalidateClassDescriptionCache()`](nsclassdescription/invalidateclassdescriptioncache().md) — Removes all `NSClassDescription` objects from the cache.
- [`register(_:for:)`](nsclassdescription/register(__for_)~3bb660.md) — Registers an `NSClassDescription` object for a given class in the `NSClassDescription` cache.

### Attribute keys

- [`attributeKeys`](nsclassdescription/attributekeys.md) — Overridden by subclasses to return the names of attributes of instances of the described class.

### Relationship keys

- [`inverse(forRelationshipKey:)`](nsclassdescription/inverse(forrelationshipkey_)~1fc059.md) — Overridden by subclasses to return the name of the inverse relationship from a relationship specified by a given key.
- [`toManyRelationshipKeys`](nsclassdescription/tomanyrelationshipkeys.md) — Overridden by subclasses to return the keys for the to-many relationship properties of instances of the described class.
- [`toOneRelationshipKeys`](nsclassdescription/toonerelationshipkeys.md) — Overridden by subclasses to return the keys for the to-one relationship properties of instances of the described class.

### Notifications

- [`NSClassDescriptionNeededForClass`](nsnotification/name-swift.struct/nsclassdescriptionneededforclass.md) — Posted by [`init(for:)`](nsclassdescription/init(for_)~a03a81.md) when a class description cannot be found for a class.

### Initializers

- [`init(forClass:)`](nsclassdescription/init(forclass_)~bb0a97.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSScriptClassDescription`](nsscriptclassdescription.md) — A scriptable class that a macOS app supports.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Script Dictionary Description

- [`NSScriptSuiteRegistry`](nsscriptsuiteregistry.md) — The top-level repository of scriptability information for an app at runtime.
- [`NSScriptClassDescription`](nsscriptclassdescription.md) — A scriptable class that a macOS app supports.
- [`NSScriptCommandDescription`](nsscriptcommanddescription.md) — A script command that a macOS app supports.
