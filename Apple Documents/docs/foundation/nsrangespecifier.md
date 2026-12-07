---
title: "NSRangeSpecifier"
path: /documentation/foundation/nsrangespecifier
url: https://developer.apple.com/documentation/foundation/nsrangespecifier
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSRangeSpecifier

*Class*

A specifier for a range of objects in a container.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSRangeSpecifier
```

## Overview

An `NSRangeSpecifier` object specifies a range (that is, an uninterrupted series) of objects in a container through two delimiting objects. The range is represented by two object specifiers, a start specifier and an end specifier, which can be of any specifier type (such as [`NSIndexSpecifier`](nsindexspecifier.md) or [`NSWhoseSpecifier`](nswhosespecifier.md) object). These specifiers are evaluated in the context of the same container object as the range specifier itself.

You don’t normally subclass `NSRangeSpecifier`.

## Topics

### Initializing a range specifier

- [`init(containerClassDescription:containerSpecifier:key:start:end:)`](nsrangespecifier/init(containerclassdescription_containerspecifier_key_start_end_)~764c3a.md) — Returns a range specifier initialized with the given properties.

### Accessing a range specifier

- [`endSpecifier`](nsrangespecifier/endspecifier.md) — Sets the object specifier representing the last object of the range to a given object.
- [`startSpecifier`](nsrangespecifier/startspecifier.md) — Returns the object specifier representing the first object of the range.

### Initializers

- [`init(coder:)`](nsrangespecifier/init(coder_)~4dd5ba.md)
- [`init(containerClassDescription:containerSpecifier:key:startSpecifier:endSpecifier:)`](nsrangespecifier/init(containerclassdescription_containerspecifier_key_startspecifier_endspecifier_)~09e33b.md)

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
- [`NSUniqueIDSpecifier`](nsuniqueidspecifier.md) — A specifier for an object in a collection (or container) by unique ID.
- [`NSWhoseSpecifier`](nswhosespecifier.md) — A specifier that indicates every object in a collection matching a condition.
- [`NSNameSpecifier`](nsnamespecifier.md) — A specifier for an object in a collection (or container) by name.
- [`NSMiddleSpecifier`](nsmiddlespecifier.md) — A specifier indicating the middle object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSIndexSpecifier`](nsindexspecifier.md) — A specifier representing an object in a collection (or container) with an index number.
- [`NSRelativeSpecifier`](nsrelativespecifier.md) — A specifier that indicates an object in a collection by its position relative to another object.
