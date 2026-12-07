---
title: "Selector"
path: /documentation/objectivec/selector
url: https://developer.apple.com/documentation/objectivec/selector
kind: struct
module: Objective-C Runtime
platforms: "iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS, watchOS 1.0+"
---

# Selector

*Structure*

**Availability:** iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS, watchOS 1.0+

```swift
@frozen struct Selector
```

## Topics

### Initializers

- [`init(_:)`](selector/init(__)~00a2b9.md)
- [`init(stringLiteral:)`](selector/init(stringliteral_)~548cd7.md)

### Default Implementations

- [CustomReflectable Implementations](selector/customreflectable-implementations.md)
- [CustomStringConvertible Implementations](selector/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`NSZone`](nszone.md)
- [`NXHashTablePrototype`](nxhashtableprototype.md)
- [`ObjCBool`](objcbool.md)
- [`ObjCClassList`](objcclasslist.md)
- [`objc_method_description`](objc_method_description.md) — Defines an Objective-C method.
- [`objc_object`](objc_object.md) — Represents an instance of a class.
- [`objc_property_attribute_t`](objc_property_attribute_t.md) — Defines a property attribute.
- [`objc_super`](objc_super-swift.struct.md) — Specifies the superclass of an instance.
