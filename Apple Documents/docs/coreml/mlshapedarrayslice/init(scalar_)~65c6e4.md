---
title: "init(scalar:)"
path: /documentation/coreml/mlshapedarrayslice/init(scalar:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayslice/init(scalar:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(scalar:)

*Initializer*

Creates a shaped array slice with exactly one value and zero dimensions.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(scalar: Scalar)
```

## Parameters

- `scalar`: A singular scalar value.

## See Also

### Creating a shaped array slice

- [`init(scalars:shape:)`](init(scalars_shape_)~f3f363.md) — Initialize with a sequence and the shape.
- [`init(mutating:shape:)`](init(mutating_shape_)~ffaf6a.md) — Creates a new `MLShapedArraySlice` using a pixel buffer as the backing storage.
