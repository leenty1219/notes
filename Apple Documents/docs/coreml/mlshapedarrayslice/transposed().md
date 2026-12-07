---
title: "transposed()"
path: /documentation/coreml/mlshapedarrayslice/transposed()
url: https://developer.apple.com/documentation/coreml/mlshapedarrayslice/transposed()
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# transposed()

*Instance Method*

Returns a new transposed shaped array

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func transposed() -> MLShapedArraySlice<Scalar>
```

## Discussion

This is equivalent to `transposed(permutation:)` where `permutation:` parameter is `[shape.count-1, shape.count-2, ..., 0]`, which reverses the shape.

```swift
let original = MLShapedArraySlice<Int32>(scalars: 0..., shape: [1, 2, 3])
let transposed = original.transposed()
transposed.shape // [3, 2, 1]
```

## See Also

### Shaping the array slice

- [`changingLayout(to:)`](changinglayout(to_)~1115d9.md) — Returns a copy with the specified buffer layout.
- [`expandingShape(at:)`](expandingshape(at_)~fc778c.md) — Returns a new shaped array with expanded dimensions
- [`reshaped(to:)`](reshaped(to_)~a2d933.md) — Returns a new reshaped shaped array.
- [`squeezingShape()`](squeezingshape().md) — Returns a new squeezed shaped array.
- [`transposed(permutation:)`](transposed(permutation_)~148432.md) — Returns a new transposed shaped array using a custom permutation.
