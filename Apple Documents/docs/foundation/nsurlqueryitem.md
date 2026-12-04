---
title: "NSURLQueryItem"
path: /documentation/foundation/nsurlqueryitem
url: https://developer.apple.com/documentation/foundation/nsurlqueryitem
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLQueryItem

*Class*

An object representing a single name/value pair for an item in the query portion of a URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSURLQueryItem
```

## Overview

In Swift, this object bridges to [`URLQueryItem`](urlqueryitem.md); use [`NSURLQueryItem`](nsurlqueryitem.md) when you need reference semantics or other Foundation-specific behavior.

You use query items with the [`queryItems`](nsurlcomponents/queryitems.md) property of an [`NSURLComponents`](nsurlcomponents.md) object.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`URLQueryItem`](urlqueryitem.md) structure, which bridges to the [`NSURLQueryItem`](nsurlqueryitem.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating a Query Item

- [`init(name:value:)`](nsurlqueryitem/init(name_value_)~cf420b.md) — Initializes a newly allocated query item with the specified name and value.

### Reading a Query Item’s Name and Value

- [`name`](nsurlqueryitem/name.md) — The name of the query item.
- [`value`](nsurlqueryitem/value.md) — The value for the query item.

### Initializers

- [`init(coder:)`](nsurlqueryitem/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
