---
title: "NSRelativeSpecifier"
path: /documentation/foundation/nsrelativespecifier
url: https://developer.apple.com/documentation/foundation/nsrelativespecifier
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSRelativeSpecifier

*Class*

A specifier that indicates an object in a collection by its position relative to another object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSRelativeSpecifier
```

## Overview

You don’t normally subclass `NSRelativeSpecifier`.

## Topics

### Initializing a relative specifier

- [`init(containerClassDescription:containerSpecifier:key:relativePosition:baseSpecifier:)`](nsrelativespecifier/init(containerclassdescription_containerspecifier_key_relativeposition_basespecifier_)~7f7f78.md) — Invokes the super class’s [`init(containerClassDescription:containerSpecifier:key:)`](nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) method and initializes the relative position and base specif...

### Accessing a relative specifier

- [`baseSpecifier`](nsrelativespecifier/basespecifier.md) — Sets the specifier for the base object.
- [`relativePosition`](nsrelativespecifier/relativeposition-swift.property.md) — Sets the relative position encapsulated by the receiver.

### Constants

- [`NSRelativeSpecifier.RelativePosition`](nsrelativespecifier/relativeposition-swift.enum.md) — These constants are used by [`relativePosition`](nsrelativespecifier/relativeposition-swift.property.md) and [`relativePosition`](nsrelativespecifier/relativeposition-swift.property.md).

### Initializers

- [`init(coder:)`](nsrelativespecifier/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSScriptObjectSpecifier`](nsscriptobjectspecifier.md) — An abstract class used to represent natural language expressions.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Object Specifiers

- [`NSScriptObjectSpecifier`](nsscriptobjectspecifier.md) — An abstract class used to represent natural language expressions.
- [`NSPropertySpecifier`](nspropertyspecifier.md) — A specifier for a simple attribute value, a one-to-one relationship, or all elements of a to-many relationship.
- [`NSPositionalSpecifier`](nspositionalspecifier.md) — A specifier for an insertion point in a container relative to another object in the container.
- [`NSRandomSpecifier`](nsrandomspecifier.md) — A specifier for an arbitrary object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSRangeSpecifier`](nsrangespecifier.md) — A specifier for a range of objects in a container.
- [`NSUniqueIDSpecifier`](nsuniqueidspecifier.md) — A specifier for an object in a collection (or container) by unique ID.
- [`NSWhoseSpecifier`](nswhosespecifier.md) — A specifier that indicates every object in a collection matching a condition.
- [`NSNameSpecifier`](nsnamespecifier.md) — A specifier for an object in a collection (or container) by name.
- [`NSMiddleSpecifier`](nsmiddlespecifier.md) — A specifier indicating the middle object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSIndexSpecifier`](nsindexspecifier.md) — A specifier representing an object in a collection (or container) with an index number.
