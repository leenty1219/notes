---
title: "ObjCBool"
path: /documentation/objectivec/objcbool
url: https://developer.apple.com/documentation/objectivec/objcbool
kind: struct
module: Objective-C Runtime
platforms: "iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS, watchOS 1.0+"
---

# ObjCBool

*Structure*

**Availability:** iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS, watchOS 1.0+

```swift
@frozen struct ObjCBool
```

## Topics

### Initializers

- [`init(_:)`](objcbool/init(__)~00a2b9.md)
- [`init(booleanLiteral:)`](objcbool/init(booleanliteral_)~6019e2.md)

### Instance Properties

- [`boolValue`](objcbool/boolvalue.md)

### Default Implementations

- [CustomReflectable Implementations](objcbool/customreflectable-implementations.md)
- [CustomStringConvertible Implementations](objcbool/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByBooleanLiteral`](../swift/expressiblebybooleanliteral.md) — A type that can be initialized with the Boolean literals `true` and `false`.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`NSZone`](nszone.md)
- [`NXHashTablePrototype`](nxhashtableprototype.md)
- [`ObjCClassList`](objcclasslist.md)
- [`Selector`](selector.md)
- [`objc_method_description`](objc_method_description.md) — Defines an Objective-C method.
- [`objc_object`](objc_object.md) — Represents an instance of a class.
- [`objc_property_attribute_t`](objc_property_attribute_t.md) — Defines a property attribute.
- [`objc_super`](objc_super-swift.struct.md) — Specifies the superclass of an instance.
