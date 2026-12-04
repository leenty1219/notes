---
title: "squeezingShape()"
path: /documentation/coreml/mlshapedarrayslice/squeezingshape()
url: https://developer.apple.com/documentation/coreml/mlshapedarrayslice/squeezingshape()
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# squeezingShape()

*Instance Method*

Returns a new squeezed shaped array.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func squeezingShape() -> MLShapedArraySlice<Scalar>
```

## Discussion

The new shape removes 1s in the original shape.

```swift
let original = MLShapedArraySlice<Int32>(scalars: 0..., shape: [1, 2, 1, 2])
let squeezed = original.squeezed()
squeezed.shape // [2, 2]
```

When all the dimensions of the original shape is one, the resultant shaped array is a scalar.

```swift
let original = MLShapedArray<Int32>(scalars: 42, shape: [1, 1])
let squeezed = original.squeezed()
squeezed.scalar // 42
```

## See Also

### Shaping the array slice

- [`changingLayout(to:)`](changinglayout(to_)~1115d9.md) — Returns a copy with the specified buffer layout.
- [`expandingShape(at:)`](expandingshape(at_)~fc778c.md) — Returns a new shaped array with expanded dimensions
- [`reshaped(to:)`](reshaped(to_)~a2d933.md) — Returns a new reshaped shaped array.
- [`transposed()`](transposed().md) — Returns a new transposed shaped array
- [`transposed(permutation:)`](transposed(permutation_)~148432.md) — Returns a new transposed shaped array using a custom permutation.
