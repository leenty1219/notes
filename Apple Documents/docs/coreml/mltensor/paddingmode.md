---
title: "MLTensor.PaddingMode"
path: /documentation/coreml/mltensor/paddingmode
url: https://developer.apple.com/documentation/coreml/mltensor/paddingmode
kind: enum
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLTensor.PaddingMode

*Enumeration*

A mode that dictates how a tensor is padded.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum PaddingMode
```

## Topics

### Padding modes

- [`MLTensor.PaddingMode.constant(_:)`](paddingmode/constant(__)~c425a7.md) — Pads the input tensor boundaries with a constant value.
- [`MLTensor.PaddingMode.reflection`](paddingmode/reflection.md) — Pads the input tensor using the reflection of the input boundary.
- [`MLTensor.PaddingMode.symmetric`](paddingmode/symmetric.md) — Pads the input tensor using the reflection of the input, including the edge value.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Padding the tensor

- [`padded(forSizes:mode:)`](padded(forsizes_mode_)~6cb3da.md) — Returns a padded tensor according to the specified padding sizes and mode.
- [`padded(forSizes:with:)`](padded(forsizes_with_)~1efe35.md) — Returns a tensor padded with the given constant according to the specified padding sizes.
