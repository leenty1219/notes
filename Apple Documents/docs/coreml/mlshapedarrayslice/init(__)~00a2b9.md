---
title: "init(_:)"
path: /documentation/coreml/mlshapedarrayslice/init(_:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayslice/init(_:)
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# init(_:)

*Initializer*

Creates a new MLShapedArraySlice using a `MLMultiArray` as a backing storage.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
init(_ multiArray: MLMultiArray)
```

## Parameters

- `multiArray`: The `MLMultiArray` object.

## Discussion

Use this initializer to access `MLMultiArray` through `MLShapedArray` interface.

Mutating operations trigger copy-on-write. Non-mutating operations access the `MLMultiArray`’s backing storage including the pixel buffer.

## See Also

### Creating a shaped array slice from another type

- [`init(concatenating:alongAxis:)`](init(concatenating_alongaxis_)~58c009.md) — Merges a sequence of shaped arrays into one shaped array along an axis.
