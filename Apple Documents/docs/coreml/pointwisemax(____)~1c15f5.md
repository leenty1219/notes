---
title: "pointwiseMax(_:_:)"
path: /documentation/coreml/pointwisemax(_:_:)
url: https://developer.apple.com/documentation/coreml/pointwisemax(_:_:)
kind: func
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# pointwiseMax(_:_:)

*Function*

Computes the element-wise minimum between two tensors.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func pointwiseMax(_ lhs: MLTensor, _ rhs: MLTensor) -> MLTensor
```

## Discussion

For example:

```swift
let x = MLTensor([1.0, 3.0, 6.0])
let y = MLTensor([6.0, 3.0, 1.0])
let z = pointwiseMax(x, y)
await z.shapedArray(of: Float.self) // is [6.0, 3.0, 6.0]
```

Shapes must be broadcastable, where the broadcasted shape becomes the shape of the output.

## See Also

### Model tensor

- [`MLTensor`](mltensor.md) — A multi-dimensional array of numerical or Boolean scalars tailored to ML use cases, containing methods to perform transformations and mathematical operations efficiently using a ML compute device.
- [`MLTensorScalar`](mltensorscalar.md) — A type that represents the tensor scalar types supported by the framework. Don’t use this type directly.
- [`MLTensorRangeExpression`](mltensorrangeexpression.md) — A type that can be used to slice a dimension of a tensor. Don’t use this type directly.
- [`pointwiseMin(_:_:)`](pointwisemin(____)~6f5512.md) — Computes the element-wise minimum of two tensors.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)~6fb06d.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
