---
title: "init(scalars:shape:)"
path: /documentation/coreml/mlshapedarray/init(scalars:shape:)
url: https://developer.apple.com/documentation/coreml/mlshapedarray/init(scalars:shape:)
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# init(scalars:shape:)

*Initializer*

Initialize with a sequence and the shape.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
init<S>(scalars: S, shape: [Int]) where Scalar == S.Element, S : Sequence
```

## Parameters

- `scalars`: The initializing sequence.
- `shape`: The shape

## Discussion

The length of the sequence must not be less than the number of scalars in the shaped array.

## See Also

### Creating a shaped array

- [`init(scalar:)`](init(scalar_)~65c6e4.md) — Creates a shaped array with exactly one value and zero dimensions.
- [`init(mutating:shape:)`](init(mutating_shape_)~ffaf6a.md) — Creates a new `MLShapedArray` using a pixel buffer as the backing storage.
