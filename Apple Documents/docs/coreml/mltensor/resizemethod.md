---
title: "MLTensor.ResizeMethod"
path: /documentation/coreml/mltensor/resizemethod
url: https://developer.apple.com/documentation/coreml/mltensor/resizemethod
kind: enum
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLTensor.ResizeMethod

*Enumeration*

A resize algorithm.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum ResizeMethod
```

## Topics

### Resize methods

- [`MLTensor.ResizeMethod.bilinear(alignCorners:)`](resizemethod/bilinear(aligncorners_)~6ed9b1.md) — The bilinear interpolation mode where values are computed using bilinear interpolation of 4 neighboring pixels.
- [`MLTensor.ResizeMethod.nearestNeighbor`](resizemethod/nearestneighbor.md) — The nearest interpolation mode where values are interpolated using the closest neighbor pixel.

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

### Resizing the tensor

- [`resized(to:method:)`](resized(to_method_)~6f7f19.md) — Resize the tensor’s spatial dimensions to size using the specified method.
