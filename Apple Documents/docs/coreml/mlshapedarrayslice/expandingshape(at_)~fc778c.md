---
title: "expandingShape(at:)"
path: /documentation/coreml/mlshapedarrayslice/expandingshape(at:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayslice/expandingshape(at:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# expandingShape(at:)

*Instance Method*

Returns a new shaped array with expanded dimensions

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func expandingShape(at axis: Int) -> MLShapedArraySlice<Scalar>
```

## Discussion

The shape of the new `MLShapedArraySlice` gets a new dimension of 1 at the specified axis index.

```swift
let original = MLShapedArraySlice<Int32>(scalars: 0..., shape: [2, 3])
let expanded = original.expanded(alongAxis: 0)
expanded.shape // [1, 2, 3]
```

## See Also

### Shaping the array slice

- [`changingLayout(to:)`](changinglayout(to_)~1115d9.md) — Returns a copy with the specified buffer layout.
- [`reshaped(to:)`](reshaped(to_)~a2d933.md) — Returns a new reshaped shaped array.
- [`squeezingShape()`](squeezingshape().md) — Returns a new squeezed shaped array.
- [`transposed()`](transposed().md) — Returns a new transposed shaped array
- [`transposed(permutation:)`](transposed(permutation_)~148432.md) — Returns a new transposed shaped array using a custom permutation.
