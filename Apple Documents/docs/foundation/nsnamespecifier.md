---
title: "NSNameSpecifier"
path: /documentation/foundation/nsnamespecifier
url: https://developer.apple.com/documentation/foundation/nsnamespecifier
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSNameSpecifier

*Class*

A specifier for an object in a collection (or container) by name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSNameSpecifier
```

## Overview

As an example, the following script specifies both an application and a window by name. In this script, the named window’s implicitly specified container is the Finder application’s list of open windows.

```objc
tell application "Finder" -- specifies an application  by name
    close window "Reports" -- specifies a window by name
end tell
```

This specifier works only for objects that have a name property. You don’t normally subclass `NSNameSpecifier`.

The evaluation of an instance of `NSNameSpecifier` follows these steps until the specified object is found:

1. If the container implements a method whose selector matches the relevant `valueIn<Key>WithName:` pattern established by scripting key-value coding, the method is invoked. This method can potentially be very fast, and it may be relatively easy to implement.
2. As is the case when evaluating any script object specifier, the container of the specified object is given a chance to evaluate the object specifier. If the container class implements the `indicesOfObjectsByEvaluatingObjectSpecifier` method, the method is invoked. This method can potentially be very fast, but it is relatively difficult to implement.
3. An instance of  `NSWhoseSpecifier` that specifies the first object whose relevant `'pnam'` attribute matches the name is synthesized and evaluated. The instance of `NSWhoseSpecifier` must search through all of the keyed elements in the container, looking for a match. The search is potentially very slow.

## Topics

### Initializing a name specifier

- [`init(containerClassDescription:containerSpecifier:key:name:)`](nsnamespecifier/init(containerclassdescription_containerspecifier_key_name_)~0f174b.md) — Invokes the super class’s [`init(containerClassDescription:containerSpecifier:key:)`](nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) method and then sets the name instance variable to `name`.

### Accessing a name specifier

- [`name`](nsnamespecifier/name.md) — Sets the name encapsulated with the receiver for the specified object in the container.

### Initializers

- [`init(coder:)`](nsnamespecifier/init(coder_)~4dd5ba.md)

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
- [`NSMiddleSpecifier`](nsmiddlespecifier.md) — A specifier indicating the middle object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSIndexSpecifier`](nsindexspecifier.md) — A specifier representing an object in a collection (or container) with an index number.
- [`NSRelativeSpecifier`](nsrelativespecifier.md) — A specifier that indicates an object in a collection by its position relative to another object.
